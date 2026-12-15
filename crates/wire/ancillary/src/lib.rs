//! # `cosplay-ancillary`
//!
//! Ancillary data trait primitives complementing `AsyncRead` and `AsyncWrite` implementations
//! capable of passing file descriptors.

use std::{os::fd::OwnedFd, sync::Arc};

/// Implemented on a readers buffer any file descriptors passed in control messages.
pub trait AncillaryReadBuffer {
    /// Retrieve any passed file descriptors *after* a data read has been performed.
    fn get_descriptors(&mut self) -> impl IntoIterator<Item = OwnedFd>;
}

/// Implemented writers which buffer any file descriptors passed in control messages.
pub trait AncillaryWriteBuffer {
    /// Put any file descriptors to pass *before* the data write is performed.
    ///
    /// This should overwrite any previous file descriptors to avoid including
    /// them in the next message to be sent.
    ///
    /// Arc usage unfortunately a consequence from the need to send a file descriptors over unix
    /// domain sockets, whilst still being able to keep a copy for later use. (Notably for file
    /// resizing.) It's either this or lots of lifetime parameters with structs
    /// containing owned fields for inbound usage, together with borrowed counterparts
    /// for outbound usage. Remains to be seen if the extra indirection causes practical
    /// performance runtime issues.
    fn set_descriptors(&mut self, fds: impl IntoIterator<Item = Arc<OwnedFd>>);
}
