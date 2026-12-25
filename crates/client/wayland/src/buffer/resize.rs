use cosplay_client_core::{ObjectHandle, RequestError};
use cosplay_protocols_wayland::wl_buffer::WlBuffer;

use crate::*;

pub trait BufferResize {
    type Error: 'static + std::error::Error;

    fn current_size(&self) -> &BufferSizeParameters;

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
