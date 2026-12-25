//! Items for working with `wl_buffer`.

mod core;
pub use core::{Available, Buffer, Committed};

mod resize;
pub use resize::{BufferResize, BufferResizeError};
