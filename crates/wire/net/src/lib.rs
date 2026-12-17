//! # `cosplay-net` - Async socket and networking primitives.
//!
//! ### Attribution
//!
//! Many parts in this crate originate from the [anchovy] crate.
//!
//! [anchovy]: https://github.com/tailwags/anchovy

mod socket;
pub(crate) use socket::UnixStreamSocket;

mod common;

mod stream;
pub use stream::UnixStream;

mod split;
pub use split::{UnixStreamReadHalf, UnixStreamWriteHalf};

/// The Wayland reference implementation sets `MAX_FDS_OUT` to 28, so the same is done here.
const FD_BUFFER_SIZE: usize = rustix::cmsg_space!(ScmRights(28));

/// Type alias for [`UnixStream`] with the the ancillary buffer size preconfigured.
pub type WaylandUnixStream = UnixStream<FD_BUFFER_SIZE>;

/// Read half returned from [`WaylandUnixStream::into_split`].
pub type WaylandUnixStreamReadHalf = UnixStreamReadHalf<FD_BUFFER_SIZE>;

/// Write half returned from [`WaylandUnixStream::into_split`].
pub type WaylandUnixStreamWriteHalf = UnixStreamWriteHalf<FD_BUFFER_SIZE>;

/// Create a connected socket pair. Primarily used for testing.
pub fn new_pair() -> std::io::Result<(WaylandUnixStream, WaylandUnixStream)> {
    let (left, right) = rustix::net::socketpair(
        rustix::net::AddressFamily::UNIX,
        rustix::net::SocketType::STREAM,
        rustix::net::SocketFlags::NONBLOCK | rustix::net::SocketFlags::CLOEXEC,
        None,
    )?;

    let left = UnixStream::new_impl(left)?;
    let right = UnixStream::new_impl(right)?;

    Ok((left, right))
}
