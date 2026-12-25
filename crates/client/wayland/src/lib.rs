//! # `cosplay-client-wayland`
//!
//! Provides [`cosplay_client_core::ObjectHandle`] wrappers for encapsulating the behaviour
//! described in the [core wayland protocol].
//!
//! Example usage may be found the project [examples].
//!
//! [core wayland protocol]: <https://wayland.app/protocols/wayland>
//! [examples]: <https://github.com/gibbz00/cosplay/tree/main/examples>

pub mod shared_memory;
pub(crate) use shared_memory::*;

pub mod buffer;
pub(crate) use buffer::*;

pub mod compositor;
pub(crate) use compositor::*;

pub mod seat;
pub(crate) use seat::*;
