use cosplay_client_core::{ObjectHandle, RequestError, ScopedObjectHandle};
use cosplay_protocols_wayland::{
    wl_buffer::WlBuffer,
    wl_shm_pool::{self, CreateBuffer, WlShmPool},
};

use crate::*;

// XXX: Any reference to `Self` should only be exposed from `Buffer<Available>` methods.
/// Coordinates interactions with `wl_shm_pool`.
///
/// Created with [`ShmHandle::create_shm_buffer`].
///
/// Drop will both queue a [`wl_shm::Release`](cosplay_protocols_wayland::wl_shm::Release) request in
/// addition to performing a local `munmap`.
#[derive(Debug)]
pub struct ShmBuffer {
    current_size: BufferSizeParameters,

    pool_handle: ScopedObjectHandle<WlShmPool>,

    /// NB: Region length may be larger than current_size len.
    ///
    /// # Safety
    ///
    /// Do not, in any circumstance, support taking out the Shm on a committed buffer,
    /// before the receival of a `wl_buffer::release` event. (See the official
    /// `wl_surface::attach` documentation for more.)
    region: ShmRegion,
}

impl ShmBuffer {
    pub(super) fn from_parts(pool_handle: ObjectHandle<WlShmPool>, current_size: BufferSizeParameters, region: ShmRegion) -> Self {
        Self { current_size, pool_handle: pool_handle.into(), region }
    }

    pub(super) fn create_buffer_request(
        pool_handle: &ObjectHandle<WlShmPool>,
        size: &BufferSizeParameters,
    ) -> Result<ObjectHandle<WlBuffer>, RequestError> {
        pool_handle.request().init_subobject(|id| CreateBuffer {
            id,
            offset: 0,
            width: size.dimensions.width as i32,
            height: size.dimensions.height as i32,
            stride: size.stride,
            format: size.format.into(),
        })
    }
}

impl ShmBuffer {
    /// Get the current size of the buffer. This size may be smaller than the
    /// size of the underlying memory region.
    pub fn current_size(&self) -> &BufferSizeParameters {
        &self.current_size
    }

    /// # Panics
    ///
    /// Panics if `src.len()` > `self.len()`.
    pub fn write(&mut self, src: &[u8]) {
        // SAFETY: ShmBufferMemory should only be exposed by an available buffer.
        unsafe { self.region.write(src) };
    }

    /// Get a mutable reference for safe buffer reads and writes.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: ShmBufferMemory should only be exposed by an available buffer.
        let slice = unsafe { self.region.as_mut_slice() };

        // Do not return entire underlying region in case of buffer shrinks.
        &mut slice[..self.current_size.len()]
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ShmMemoryResizeError {
    #[error("Failed to forward pool resize request: {0}")]
    ResizeRequest(RequestError),
    #[error("Failed to forward buffer create request: {0}")]
    CreateRequest(RequestError),
    #[error("Failed to perform memory remap: {0}")]
    MemoryRemap(#[from] std::io::Error),
}

impl BufferResize for ShmBuffer {
    type Error = ShmMemoryResizeError;

    fn current_size(&self) -> &BufferSizeParameters {
        &self.current_size
    }

    fn resize(&mut self, new_size: BufferSizeParameters) -> Result<ObjectHandle<WlBuffer>, Self::Error> {
        // FIXME: update self.current_len

        // shm_pool::resize: "This request can only be used to make the pool bigger."
        if self.region.len() < new_size.len() {
            // SAFETY: resize only through an buffer which is available.
            unsafe { self.region.resize(new_size.len) }?;

            // TODO: Force sync to prevent client read/writes before server has finished mremap?
            self.pool_handle
                .request()
                .enqueue(wl_shm_pool::Resize { size: new_size.size })
                .map_err(ShmMemoryResizeError::ResizeRequest)?;
        }

        let buffer = Self::create_buffer_request(&self.pool_handle, &self.current_size).map_err(ShmMemoryResizeError::CreateRequest)?;

        self.current_size = new_size;

        Ok(buffer)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use cosplay_agent::geometry::Dimensions;
    use cosplay_client_core::TestDriver;
    use cosplay_protocols_wayland::{
        wl_buffer,
        wl_shm::PixelFormat,
        wl_shm_pool::{self, CreateBuffer},
    };

    use super::*;

    #[test]
    fn destroy_handles_on_drop() {
        let mut driver = TestDriver::new();
        let wl_shm_pool = driver.bind_raw::<WlShmPool>();

        let wl_buffer = wl_shm_pool
            .request()
            .init_subobject(|id| CreateBuffer {
                id,
                offset: 0,
                width: 1,
                height: 1,
                stride: 4,
                format: PixelFormat::Argb8888.into(),
            })
            .unwrap();

        let pool_id = wl_shm_pool.id();
        let buffer_id = wl_buffer.id();

        let shm_ptr = ShmRegion::new(NonZeroUsize::new(4).unwrap()).unwrap();

        let size = BufferSizeParameters::new(Dimensions { width: 1, height: 1 }, PixelFormat::Argb8888).unwrap();

        let memory = ShmBuffer::from_parts(wl_shm_pool, size, shm_ptr);
        let buffer = unsafe { Buffer::from_parts(wl_buffer, memory) };

        drop(buffer);

        driver.assert_outbound_request::<CreateBuffer>(pool_id);
        driver.assert_outbound_request::<wl_buffer::Destroy>(buffer_id);
        driver.assert_outbound_request::<wl_shm_pool::Destroy>(pool_id);
    }

    #[test]
    fn grow_updates_region() {
        let height_0 = 1;
        let width_0 = 1;
        let format = PixelFormat::Argb8888;
        let total_0 = 4;
        let total_1 = 400;

        let mut driver = TestDriver::new();
        let wl_shm_pool = driver.bind_raw::<WlShmPool>();

        let wl_buffer = wl_shm_pool
            .request()
            .init_subobject(|id| CreateBuffer {
                id,
                offset: 0,
                width: width_0,
                height: height_0,
                stride: 4,
                format: format.into(),
            })
            .unwrap();

        let shm_ptr = ShmRegion::new(NonZeroUsize::new(total_0).unwrap()).unwrap();
        let size = BufferSizeParameters::new(Dimensions { width: width_0 as u16, height: height_0 as u16 }, PixelFormat::Argb8888).unwrap();

        let memory = ShmBuffer::from_parts(wl_shm_pool, size, shm_ptr);
        let mut buffer = unsafe { Buffer::from_parts(wl_buffer, memory) };

        assert_eq!(total_0, buffer.memory().current_size.len());
        assert_eq!(total_0, buffer.memory_mut().as_mut_slice().len());
        assert_eq!(total_0, buffer.memory().region.len());

        let mut buffer = buffer.resize(Dimensions { width: 10, height: 10 }).unwrap();

        assert_eq!(total_1, buffer.memory().current_size.len());
        assert_eq!(total_1, buffer.memory_mut().as_mut_slice().len());
        assert_eq!(total_1, buffer.memory().region.len());
    }

    #[test]
    fn shrink_updates_length_and_slice() {
        let height_0 = 10;
        let width_0 = 10;
        let format = PixelFormat::Argb8888;
        let total_0 = 400;

        let mut driver = TestDriver::new();
        let wl_shm_pool = driver.bind_raw::<WlShmPool>();

        let wl_buffer = wl_shm_pool
            .request()
            .init_subobject(|id| CreateBuffer {
                id,
                offset: 0,
                width: width_0,
                height: height_0,
                stride: 40,
                format: format.into(),
            })
            .unwrap();

        let shm_ptr = ShmRegion::new(NonZeroUsize::new(total_0).unwrap()).unwrap();

        let size = BufferSizeParameters::new(Dimensions { width: width_0 as u16, height: height_0 as u16 }, PixelFormat::Argb8888).unwrap();

        let memory = ShmBuffer::from_parts(wl_shm_pool, size, shm_ptr);
        let mut buffer = unsafe { Buffer::from_parts(wl_buffer, memory) };

        assert_eq!(total_0, buffer.memory().current_size.len());
        assert_eq!(total_0, buffer.memory_mut().as_mut_slice().len());
        assert_eq!(total_0, buffer.memory().region.len());

        let mut buffer = buffer.resize(Dimensions { width: 1, height: 1 }).unwrap();

        // Updates buffer size.
        assert_eq!(4, buffer.memory().current_size.len());
        // And does not return the entire backing slice.
        assert_eq!(4, buffer.memory_mut().as_mut_slice().len());
        // But backing memory map still remains unaffected.
        assert_eq!(total_0, buffer.memory().region.len());
    }
}
