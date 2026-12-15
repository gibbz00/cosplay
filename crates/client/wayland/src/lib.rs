//! # `cosplay-client-wayland`
//!
//! Provides [`cosplay_client_core::ObjectHandle`] wrappers for encapsulating the behaviour
//! described in the core Wayland protocol.

pub mod shared_memory;
pub(crate) use shared_memory::*;

pub mod compositor;
pub(crate) use compositor::*;

pub mod seat;
pub(crate) use seat::*;
