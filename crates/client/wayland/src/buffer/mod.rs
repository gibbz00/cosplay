mod core;
pub use core::{Available, Buffer, Committed};

mod resize;
pub use resize::{BufferResize, BufferResizeError};
