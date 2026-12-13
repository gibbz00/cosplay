use std::num::NonZeroUsize;

use cosplay_agent::geometry::Dimensions;
use cosplay_core_client::RequestError;
use cosplay_protocols_wayland::wl_shm::PixelFormat;

pub(crate) struct BufferSizeParameters {
    // Derived from size.
    pub(crate) len: NonZeroUsize,
    pub(crate) size: i32,
    pub(crate) height: i32,
    pub(crate) width: i32,
    pub(crate) stride: i32,
}

#[derive(Debug, thiserror::Error)]
pub enum BufferSizeError {
    #[error("Bytes per pixel for format not known.")]
    UnknownPixelDensity,
    #[error("Requested size does not fit into protocol message argument.")]
    SizeOverflow,
    #[error("Requested size can not be zero.")]
    ZeroSized,
}

impl BufferSizeParameters {
    pub(crate) fn new(dimensions: Dimensions, format: PixelFormat) -> Result<Self, BufferSizeError> {
        // i32 used used in the wire protocol but doesn't make
        // sense to be negative from a user's standpoint.
        let height = dimensions.height as i32;
        let width = dimensions.width as i32;
        let bytes_per_pixel = cosplay_agent::pixel_format::bytes_per_pixel(format).ok_or(BufferSizeError::UnknownPixelDensity)?;
        // u16 * u8 can't overflow a i32.
        let stride = width * (bytes_per_pixel as i32);
        let size = stride.checked_mul(height).ok_or(BufferSizeError::SizeOverflow)?;
        let len = NonZeroUsize::new(size as usize).ok_or(BufferSizeError::ZeroSized)?;

        Ok(Self { len, size, height, width, stride })
    }
}

#[derive(Debug, thiserror::Error)]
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
