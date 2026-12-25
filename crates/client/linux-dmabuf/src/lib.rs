//! # `cosplay-client-linux-dmabuf`
//!
//! Provides [`cosplay_client_core::ObjectHandle`] wrappers for encapsulating the behaviour
//! described in the [Linux DMA-BUF wayland protocol].
//!
//! See [`LinuxDmaBuf`] for how to get started with binding to the protocol global.
//!
//! Example usage may be found the project [examples].
//!
//! [Linux DMA-BUF wayland protocol]: <https://wayland.app/protocols/linux-dmabuf-v1#zwp_linux_dmabuf_v1>
//! [examples]: <https://github.com/gibbz00/cosplay/tree/main/examples>

mod global;
pub use global::LinuxDmaBuf;

mod feedback;
pub use feedback::{FeedbackFrame, FeedbackFrameError, LinuxDmaBufFeedback};

mod format_table;
pub(crate) use format_table::FormatTable;
pub use format_table::{FormatTableError, TrancheFormats, TrancheFormatsAppendError};

mod params;
pub use params::{AddParams, CreateBufferError, CreateParams, LinuxDmaBufParams, Pending, Ready};
