use std::marker::PhantomData;

use cosplay_agent::geometry::Dimensions;
use cosplay_client_core::{ObjectEventsError, ObjectHandle, RequestError, ScopedObjectHandle};
use cosplay_codec::ObjectId;
use cosplay_protocols_wayland::{
    wl_buffer::{self, WlBuffer},
    wl_shm_pool::{self, CreateBuffer, WlShmPool},
};

use crate::*;

/// Type state marker for [`ShmBuffer`].
pub struct Committed {
    _priv: (),
}

/// Type state marker for [`ShmBuffer`].
pub struct Available {
    _priv: (),
}

/// Type-safe wrapper for reading and writing to shared memory buffers.
///
/// Coordinates interactions with `wl_shm_pool`, and `wl_buffer`.
///
/// Created with [`ShmHandle::create_shm_buffer`].
///
/// Drop will both queue a [`wl_shm::Release`](cosplay_protocols_wayland::wl_shm::Release) request in
/// addition to performing a local `munmap`.
pub struct ShmBuffer<S> {
    state_marker: PhantomData<S>,

    size: BufferSizeParameters,

    pool_handle: ScopedObjectHandle<WlShmPool>,
    /// Buffer can safely be destroyed before compositor is done with processing the a surface
    /// commit as long as ShmRegion isn't taken and used for something else.
    buffer_handle: ScopedObjectHandle<WlBuffer>,
    /// NB: Region length may be larger than current dimensions * bytes per pixel.
    ///
    /// # Safety
    ///
    /// Do not, in any circumstance, support taking out the Shm on a committed buffer,
    /// before the receival of a `wl_buffer::release` event. (See the official
    /// `wl_surface::attach` documentation for more.)
    region: ShmRegion,
}

// WORKAROUND: avoid Debug bounds on S which comes with std derive.
impl<S> std::fmt::Debug for ShmBuffer<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShmBuffer")
            .field("state_marker", &self.state_marker)
            .field("size", &self.size)
            .field("pool_handle", &self.pool_handle)
            .field("buffer_handle", &self.buffer_handle)
            .field("region", &self.region)
            .finish()
    }
}

impl<S> ShmBuffer<S> {
    pub(crate) fn id(&self) -> ObjectId<WlBuffer> {
        self.buffer_handle.id()
    }

    /// Returns `width * height * bytes_per_pixel`.
    // Never empty since ShmRegion::new requires len of NonZeroUsize.
    #[expect(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.size.len.get()
    }

    /// Get buffer dimensions.
    ///
    /// Use [`ShmBuffer::len`] to get the total number of bytes in use.
    pub fn dimensions(&self) -> Dimensions {
        self.size.dimensions
    }
}

impl ShmBuffer<Available> {
    pub(super) fn new(
        size: BufferSizeParameters,
        pool_handle: ScopedObjectHandle<WlShmPool>,
        region: ShmRegion,
    ) -> Result<Self, RequestError> {
        let buffer_handle = Self::create_buffer_request(&pool_handle, &size)?;
        Ok(Self::from_parts(size, pool_handle, buffer_handle, region))
    }

    fn from_parts(
        size: BufferSizeParameters,
        pool_handle: ScopedObjectHandle<WlShmPool>,
        buffer_handle: ObjectHandle<WlBuffer>,
        region: ShmRegion,
    ) -> Self {
        Self {
            state_marker: PhantomData,
            size,
            pool_handle,
            buffer_handle: buffer_handle.into(),
            region,
        }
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

    /// Expected to only be called in [`SurfaceHandle::<Pending>::commit`].
    pub(crate) fn committed(self) -> ShmBuffer<Committed> {
        let Self { size, pool_handle, buffer_handle, region, .. } = self;
        ShmBuffer { state_marker: PhantomData, size, pool_handle, buffer_handle, region }
    }
}

/// Mutable access to the shared memory region.
///
/// # Safety
///
/// Server should only read from buffer if the buffer is committed. This
/// invariant is ensured by returning said buffer as `Shmbuffer<Committed>` from
/// `SurfaceHandle::commit`. Conversely, `ShmBuffer<Available>` represents a
/// state in which the client can expect exclusive read write to the internally
/// held shared memory mapped region.
impl ShmBuffer<Available> {
    /// # Panics
    ///
    /// Panics if `src.len()` > `self.len()`.
    pub fn write(&mut self, src: &[u8]) {
        // SAFETY: See safety section of implementation block comment.
        unsafe { self.region.write(src) };
    }

    /// Get a mutable reference for safe buffer reads and writes.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        // In case of buffer shrinks.
        let len = self.len();

        // SAFETY: See safety section of implementation block comment.
        let slice = unsafe { self.region.as_mut_slice() };

        &mut slice[..len]
    }

    /// Takes ownership of self to prevent the buffer from being reused in a semi-broken state in
    /// case of an resize error.
    //
    // IMPROVEMENT: Support changing pixel format on resize? Would require
    // re-check of supported formats from wl_shm. (Using an additional resize
    // which takes shm by reference?)
    pub fn resize(mut self, dimensions: Dimensions) -> Result<Self, BufferResizeError> {
        if self.size.dimensions == dimensions {
            return Ok(self);
        }

        // NB: Do not continue if destroy fails. Unscope therefore
        // the object to send a singular *fallible* destroy request.
        self.buffer_handle
            .unscope()
            .request()
            .enqueue(wl_buffer::Destroy)
            .map_err(BufferResizeError::DestroyRequest)?;

        let new_size = BufferSizeParameters::new(dimensions, self.size.format)?;

        // shm_pool::resize: "This request can only be used to make the pool bigger."
        if self.region.len() < new_size.len.get() {
            // SAFETY: See safety section of implementation block comment.
            unsafe { self.region.resize(new_size.len)? };

            // TODO: Force sync to prevent client read/writes before server has finished mremap?
            self.pool_handle
                .request()
                .enqueue(wl_shm_pool::Resize { size: new_size.size })
                .map_err(BufferResizeError::ResizeRequest)?;
        }

        Self::new(new_size, self.pool_handle, self.region).map_err(BufferResizeError::CreateRequest)
    }
}

impl ShmBuffer<Committed> {
    /// Wait for a committed buffer to be released by the server, for it to then
    /// be available for making reads and writes to.
    // FIXME: Return commit buffer back if event error?
    pub async fn release(mut self) -> Result<ShmBuffer<Available>, ObjectEventsError> {
        // wl_buffer interface is frozen to one event, no need to match on them.
        self.buffer_handle.event().recv().await?;

        let Self { size, pool_handle, buffer_handle, region, .. } = self;
        Ok(ShmBuffer { state_marker: PhantomData, size, pool_handle, buffer_handle, region })
    }
}

/// Error returned from [`ShmBuffer::resize`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum BufferResizeError {
    #[error("Failed to forward buffer destroy request: {0}")]
    DestroyRequest(RequestError),
    #[error("Failed to forward pool resize request: {0}")]
    ResizeRequest(RequestError),
    #[error("Failed to forward buffer create request: {0}")]
    CreateRequest(RequestError),
    #[error("Invalid buffer size parameters provided: {0}")]
    SizeError(#[from] BufferSizeError),
    #[error("Failed to perform memory remap: {0}")]
    MemoryRemap(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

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

        let shm_buffer = ShmBuffer::from_parts(size, wl_shm_pool.into(), wl_buffer, shm_ptr);

        drop(shm_buffer);

        driver.assert_outbound_request::<CreateBuffer>(pool_id);
        driver.assert_outbound_request::<wl_shm_pool::Destroy>(pool_id);
        driver.assert_outbound_request::<wl_buffer::Destroy>(buffer_id);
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

        let mut shm_buffer = ShmBuffer::from_parts(size, wl_shm_pool.into(), wl_buffer, shm_ptr);

        assert_eq!(total_0, shm_buffer.len());
        assert_eq!(total_0, shm_buffer.as_mut_slice().len());
        assert_eq!(total_0, shm_buffer.region.len());

        let mut shm_buffer = shm_buffer.resize(Dimensions { width: 10, height: 10 }).unwrap();

        assert_eq!(total_1, shm_buffer.len());
        assert_eq!(total_1, shm_buffer.as_mut_slice().len());
        assert_eq!(total_1, shm_buffer.region.len());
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

        let mut shm_buffer = ShmBuffer::from_parts(size, wl_shm_pool.into(), wl_buffer, shm_ptr);

        assert_eq!(total_0, shm_buffer.len());
        assert_eq!(total_0, shm_buffer.as_mut_slice().len());
        assert_eq!(total_0, shm_buffer.region.len());

        let mut shm_buffer = shm_buffer.resize(Dimensions { width: 1, height: 1 }).unwrap();

        // Updates buffer size.
        assert_eq!(4, shm_buffer.len());
        // And does not return the entire backing slice.
        assert_eq!(4, shm_buffer.as_mut_slice().len());
        // But backing memory map still remains unaffected.
        assert_eq!(total_0, shm_buffer.region.len());
    }
}
