use std::num::NonZeroUsize;

use cosplay_agent::geometry::Dimensions;
use cosplay_protocols_wayland::wl_shm::PixelFormat;

#[derive(Debug)]
pub struct BufferSizeParameters {
    pub(crate) format: PixelFormat,
    // Derived from size.
    pub(crate) len: NonZeroUsize,
    pub(crate) size: i32,
    pub(crate) dimensions: Dimensions,
    pub(crate) stride: i32,
}

/// Error returned from attempting to create or resize buffers with invalid size parameters.
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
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

        Ok(Self { format, len, size, dimensions, stride })
    }
}

impl BufferSizeParameters {
    /// Returns `width * height * bytes_per_pixel`.
    pub fn len(&self) -> usize {
        self.len.get()
    }

    /// Get buffer dimensions.
    ///
    /// Use [`Self::len`] to get the total number of bytes in use.
    pub fn dimensions(&self) -> Dimensions {
        self.dimensions
    }
}
