//! Items for managing shared memory backed buffers.

mod region;
pub use region::CreateShmRegionError;
pub(crate) use region::ShmRegion;

mod shm;
pub use shm::{CreateShmBufferError, ShmHandle};

mod buffer;
pub use buffer::ShmBuffer;

mod buffer_size;
pub use buffer_size::BufferSizeError;
pub(crate) use buffer_size::BufferSizeParameters;
