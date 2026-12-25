use std::collections::HashSet;

use cosplay_agent::geometry::Dimensions;
use cosplay_client_core::*;
use cosplay_protocols_wayland::wl_shm::{self, PixelFormat, WlShm};

use crate::*;

/// Handle to a `wl_shm` instance.
pub struct ShmHandle {
    inner: ScopedObjectHandle<WlShm>,
    supported_formats: HashSet<PixelFormat>,
}

impl GlobalHandle for ShmHandle {
    type Interface = WlShm;

    fn from_raw(handle: ObjectHandle<Self::Interface>) -> Self {
        Self { inner: handle.into(), supported_formats: Default::default() }
    }
}

impl ShmHandle {
    /// Get the internally buffered set of supported formats as announced by the server.
    ///
    /// Note that the internal buffer may be out of sync with queued inbound events. Most
    /// users will want to first call [`Self::sync_supported_formats`].
    pub fn get_supported_formats(&self) -> &HashSet<PixelFormat> {
        &self.supported_formats
    }

    /// Checks if any new supported pixel formats have been announced by the
    /// server and updates the internal set accordingly. The set can then be
    /// inspected with [`Self::get_supported_formats`].
    pub fn sync_supported_formats(&mut self) -> Result<(), ObjectEventsError> {
        for inbound_result in self.inner.event().iter() {
            match inbound_result? {
                wl_shm::WlShmEvent::Format(format) => {
                    let format = format.format.inner();
                    self.supported_formats.insert(format);
                }
            }
        }

        Ok(())
    }
}

/// Error returned from [`ShmHandle::create_shm_buffer`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum CreateShmBufferError {
    #[error("Format not processed from a `wl_shm::format` event.")]
    UnsupportedPixelFormat,
    #[error("Invalid buffer size parameters provided: {0}")]
    SizeError(#[from] BufferSizeError),
    #[error("Failed to create shared memory region: {0}")]
    CreateShmPtr(#[from] CreateShmRegionError),
    #[error("Failed to request `wl_shm::create_pool`.")]
    CreatePool(RequestError),
    #[error("Failed to request `wl_shm_pool::create_buffer`: {0}")]
    CreateBuffer(RequestError),
}

impl ShmHandle {
    /// Create a buffer without creating a standalone pool handle. (The `wl_shm_pool` is held within
    /// the wrapped `wl_buffer`)
    ///
    /// This should cover the majority of simpler pooling uses-cases without turning into the pool a
    /// full-blown memory allocator. Thus avoiding fragmentation handling whilst still
    /// supporting mmap reuse; "just" reuse the buffer.
    ///
    /// Additional benefits from both the implementation and user perspective include:
    ///
    /// - Size changes need not be coordinated between pool and buffer handles.
    ///
    /// - No error handling for trying to take a buffer from a pool with too few bytes remaining.
    ///
    /// - No overhead of managing how buffers are returned to the parent pool.
    ///
    /// - Pool size is often a function of expected pixel format, width, and height. Passing them
    ///   upfront removes the possibility of sizing errors from being returned in a
    ///   `wl_shm_pool::create_buffer` .
    ///
    /// - Pixel format support is held in `wl_shm`, but passed as as argument to
    ///   `wl_shm_pool::create_buffer`. Avoiding the intermediary handle removes the need sync
    ///   supported formats between handles.
    ///
    /// # Pixel Format Support
    ///
    /// First thing `create_shm_buffer()` does is to check if the requested pixel format exists
    /// in the internal set of supported formats. This set is in turn only populated by calling
    /// [`Self::sync_supported_formats`]. As such, the user is expected to have synced the supported
    /// formats at startup, or risk receiving [`CreateShmBufferError::UnsupportedPixelFormat`]
    /// indefinitely.
    ///
    /// ```
    /// use cosplay_client_core::{RegistryHandle, SyncHandle};
    /// use cosplay_client_wayland::shared_memory::ShmHandle;
    /// use cosplay_agent::geometry::Dimensions;
    /// use cosplay_protocols_wayland::wl_shm::PixelFormat;
    ///
    /// async fn run(
    ///     registry_handle: &mut RegistryHandle,
    ///     sync_handle: &SyncHandle,
    /// ) -> Result<(), Box<dyn std::error::Error>> {
    ///     let mut shm_handle = registry_handle.bind::<ShmHandle>()?;
    ///
    ///     // Sync roundtrip to ensure that the server has finished its announcement of
    ///     // all supported pixel formats over `wl_shm::format` events.
    ///     sync_handle.sync().await?;
    ///
    ///     shm_handle.sync_supported_formats()?;
    ///
    ///     // It can now be assumed that `shm_handle` knows about all formats currently supported by the compositor.
    ///     let _buffer = shm_handle.create_shm_buffer(Dimensions { width: 128, height: 128 }, PixelFormat::Argb8888)?;
    ///
    ///     Ok(())
    /// }
    /// ````
    pub fn create_shm_buffer(
        &self,
        dimensions: Dimensions,
        format: PixelFormat,
    ) -> Result<Buffer<Available, ShmBuffer>, CreateShmBufferError> {
        if !self.supported_formats.contains(&format) {
            return Err(CreateShmBufferError::UnsupportedPixelFormat);
        }

        let size_parameters = BufferSizeParameters::new(dimensions, format)?;

        let shm_region = ShmRegion::new(size_parameters.len)?;

        let raw_pool_handle = self
            .inner
            .request()
            .init_subobject(|id| wl_shm::CreatePool { id, fd: shm_region.clone_fd(), size: size_parameters.size })
            .map_err(CreateShmBufferError::CreatePool)?;

        let raw_buffer =
            ShmBuffer::create_buffer_request(&raw_pool_handle, &size_parameters).map_err(CreateShmBufferError::CreateBuffer)?;

        let memory = ShmBuffer::from_parts(raw_pool_handle, size_parameters, shm_region);

        // SAFETY: Buffer has not yet been committed to any server.
        let buffer = unsafe { Buffer::from_parts(raw_buffer, memory) };

        Ok(buffer)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    #[test]
    fn sync_supported_formats() {
        let mut driver = TestDriver::new();
        let mut shm_handle = driver.bind_global::<ShmHandle>();

        assert!(shm_handle.supported_formats.is_empty());

        shm_handle.sync_supported_formats().unwrap();

        assert!(shm_handle.supported_formats.is_empty());

        driver.send_event(shm_handle.inner.id(), wl_shm::Format { format: PixelFormat::C8.into() });
        driver.send_event(shm_handle.inner.id(), wl_shm::Format { format: PixelFormat::Xrgb4444.into() });

        shm_handle.sync_supported_formats().unwrap();

        assert!(shm_handle.supported_formats.contains(&PixelFormat::C8));
        assert!(shm_handle.supported_formats.contains(&PixelFormat::Xrgb4444));
    }

    #[test]
    fn send_release_on_drop() {
        let mut driver = TestDriver::new();
        let shm_handle = driver.bind_global::<ShmHandle>();

        driver.assert_queued_destructor_on_drop::<wl_shm::Release, _>(shm_handle.inner.id(), shm_handle);
    }

    #[test]
    fn create_buffer_unknown_format_err() {
        let mut driver = TestDriver::new();
        let shm_handle = driver.bind_global::<ShmHandle>();

        let error = shm_handle
            .create_shm_buffer(Dimensions { width: 0, height: 0 }, PixelFormat::Argb8888)
            .unwrap_err();
        assert_matches!(error, CreateShmBufferError::UnsupportedPixelFormat);
    }

    #[test]
    fn create_buffer_unknown_density_err() {
        let mut driver = TestDriver::new();
        let mut shm_handle = driver.bind_global::<ShmHandle>();

        shm_handle.supported_formats.insert(PixelFormat::Other(0));

        let error = shm_handle
            .create_shm_buffer(Dimensions { width: 0, height: 0 }, PixelFormat::Other(0))
            .unwrap_err();

        assert_matches!(error, CreateShmBufferError::SizeError(BufferSizeError::UnknownPixelDensity));
    }

    #[test]
    fn create_buffer_size_overflow() {
        let mut driver = TestDriver::new();
        let mut shm_handle = driver.bind_global::<ShmHandle>();

        shm_handle.supported_formats.insert(PixelFormat::Y8);

        assert_matches!(
            shm_handle.create_shm_buffer(Dimensions { width: u16::MAX, height: u16::MAX }, PixelFormat::Y8),
            Err(CreateShmBufferError::SizeError(BufferSizeError::SizeOverflow))
        );
    }

    #[test]
    fn create_buffer_with_stride() {
        let mut driver = TestDriver::new();
        let mut shm_handle = driver.bind_global::<ShmHandle>();

        shm_handle.supported_formats.insert(PixelFormat::Argb8888);
        shm_handle.supported_formats.insert(PixelFormat::Y8);

        let buffer = shm_handle
            .create_shm_buffer(Dimensions { width: 2, height: 2 }, PixelFormat::Argb8888)
            .unwrap();
        assert_eq!(2 * 2 * 4, buffer.memory().current_size().len());

        let buffer = shm_handle
            .create_shm_buffer(Dimensions { width: 2, height: 2 }, PixelFormat::Y8)
            .unwrap();
        assert_eq!(2 * 2, buffer.memory().current_size().len());
    }
}
