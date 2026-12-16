use std::marker::PhantomData;

use cosplay_agent::geometry::Dimensions;
use cosplay_client_core::{ObjectEventsError, ObjectHandle, RequestError, ScopedObjectHandle};
use cosplay_codec::ObjectId;
use cosplay_protocols_wayland::{
    wl_buffer::{self, WlBuffer},
    wl_shm::PixelFormat,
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
/// Drop will both queue a [`wl_shm::Release`] request in
/// addition to performing a local `munmap`.
pub struct ShmBuffer<S> {
    state_marker: PhantomData<S>,

    pixel_format: PixelFormat,
    dimensions: Dimensions,

    pool_handle: ScopedObjectHandle<WlShmPool>,
    /// Buffer can safely be destroyed before compositor is done with processing the a surface
    /// commit as long as ShmRegion isn't taken and used for something else.
    buffer_handle: ScopedObjectHandle<WlBuffer>,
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
            .field("pixel_format", &self.pixel_format)
            .field("dimensions", &self.dimensions)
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
        self.region.len()
    }

    /// Get buffer dimensions.
    ///
    /// Use [`ShmBuffer::len`] to get the total number of bytes in use.
    pub fn dimensions(&self) -> Dimensions {
        self.dimensions
    }
}

impl ShmBuffer<Available> {
    pub(super) fn new(
        pixel_format: PixelFormat,
        dimensions: Dimensions,
        size_parameters: &BufferSizeParameters,
        pool_handle: ScopedObjectHandle<WlShmPool>,
        region: ShmRegion,
    ) -> Result<Self, RequestError> {
        let buffer_handle = Self::create_buffer_request(&pool_handle, pixel_format, size_parameters)?;
        Ok(Self::from_parts(pixel_format, dimensions, pool_handle, buffer_handle, region))
    }

    fn from_parts(
        pixel_format: PixelFormat,
        dimensions: Dimensions,
        pool_handle: ScopedObjectHandle<WlShmPool>,
        buffer_handle: ObjectHandle<WlBuffer>,
        region: ShmRegion,
    ) -> Self {
        Self {
            pixel_format,
            dimensions,
            state_marker: PhantomData,
            pool_handle,
            buffer_handle: buffer_handle.into(),
            region,
        }
    }

    pub(super) fn create_buffer_request(
        pool_handle: &ObjectHandle<WlShmPool>,
        pixel_format: PixelFormat,
        size_parameters: &BufferSizeParameters,
    ) -> Result<ObjectHandle<WlBuffer>, RequestError> {
        pool_handle.request().init_subobject(|id| CreateBuffer {
            id,
            offset: 0,
            width: size_parameters.width,
            height: size_parameters.height,
            stride: size_parameters.stride,
            format: pixel_format.into(),
        })
    }

    /// Expected to only be called in [`SurfaceHandle::<Pending>::commit`].
    pub(crate) fn committed(self) -> ShmBuffer<Committed> {
        let Self { pixel_format, dimensions, pool_handle, buffer_handle, region, .. } = self;

        ShmBuffer {
            pixel_format,
            state_marker: PhantomData,
            dimensions,
            pool_handle,
            buffer_handle,
            region,
        }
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
        // SAFETY: See safety section of implementation block comment.
        unsafe { self.region.as_mut_slice() }
    }

    /// Takes ownership of self to prevent the buffer from being reused in a semi-broken state in
    /// case of an resize error.
    //
    // IMPROVEMENT: Support changing pixel format on resize? Would require
    // re-check of supported formats from wl_shm. (Using an additional resize
    // which takes shm by reference?)
    pub fn resize(mut self, dimensions: Dimensions) -> Result<Self, BufferResizeError> {
        if self.dimensions == dimensions {
            return Ok(self);
        }

        // NB: Do not continue if destroy fails. Unscope therefore
        // the object to send a singular *fallible* destroy request.
        self.buffer_handle
            .unscope()
            .request()
            .enqueue(wl_buffer::Destroy)
            .map_err(BufferResizeError::DestroyRequest)?;

        let size_parameters = BufferSizeParameters::new(dimensions, self.pixel_format)?;

        if self.region.len() < size_parameters.len.get() {
            // SAFETY: See safety section of implementation block comment.
            unsafe { self.region.resize(size_parameters.len)? };

            // TODO: Force sync to prevent client read/writes before server has finished mremap?
            self.pool_handle
                .request()
                .enqueue(wl_shm_pool::Resize { size: size_parameters.size })
                .map_err(BufferResizeError::ResizeRequest)?;
        }

        Self::new(self.pixel_format, dimensions, &size_parameters, self.pool_handle, self.region).map_err(BufferResizeError::CreateRequest)
    }
}

impl ShmBuffer<Committed> {
    /// Wait for a committed buffer to be released by the server, for it to then
    /// be available for making reads and writes to.
    // FIXME: Return commit buffer back if event error?
    pub async fn release(mut self) -> Result<ShmBuffer<Available>, ObjectEventsError> {
        // wl_buffer interface is frozen to one event, no need to match on them.
        self.buffer_handle.event().recv().await?;

        let Self { pixel_format, dimensions, pool_handle, buffer_handle, region, .. } = self;

        Ok(ShmBuffer {
            pixel_format,
            state_marker: PhantomData,
            dimensions,
            pool_handle,
            buffer_handle,
            region,
        })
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
                width: 0,
                height: 0,
                stride: 0,
                format: PixelFormat::Argb8888.into(),
            })
            .unwrap();

        let pool_id = wl_shm_pool.id();
        let buffer_id = wl_buffer.id();

        let shm_ptr = ShmRegion::new(NonZeroUsize::new(1).unwrap()).unwrap();

        let shm_buffer = ShmBuffer::from_parts(
            PixelFormat::Argb8888,
            Dimensions { width: 0, height: 0 },
            wl_shm_pool.into(),
            wl_buffer,
            shm_ptr,
        );

        drop(shm_buffer);

        driver.assert_outbound_request::<CreateBuffer>(pool_id);
        driver.assert_outbound_request::<wl_shm_pool::Destroy>(pool_id);
        driver.assert_outbound_request::<wl_buffer::Destroy>(buffer_id);
    }
}
