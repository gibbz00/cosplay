use cosplay_client_core::{ObjectHandle, RequestError};
use cosplay_protocols_wayland::wl_buffer::WlBuffer;

use crate::*;

/// Implemented on the Memory type parameter of [`Buffer`].
pub trait BufferResize {
    /// Error caused by [`Self::resize`].
    type Error: 'static + std::error::Error;

    /// Return the current size of the buffer. This may be smaller than the backing memory.
    fn current_size(&self) -> &BufferSizeParameters;

    /// Resize the backing memory, and return a new buffer handle of the new size.
    ///
    /// Called by [`Buffer::resize`]
    fn resize(&mut self, new_size: BufferSizeParameters) -> Result<ObjectHandle<WlBuffer>, Self::Error>;
}

/// Error returned from [`ShmBuffer::resize`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum BufferResizeError {
    #[error("Invalid buffer size parameters provided: {0}")]
    SizeError(#[from] BufferSizeError),
    #[error("Failed to forward buffer destroy request: {0}")]
    DestroyRequest(RequestError),
    #[error("Failed to forward resize to underlying memory object.")]
    MemoryResize(Box<dyn std::error::Error>),
}
