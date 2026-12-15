//! # `cosplay-client-xdg-shell`
//!
//! Provides [`cosplay_client_core::ObjectHandle`] wrappers for encapsulating the behaviour
//! described in the [XDG shell wayland protocol].
//!
//! See [`XdgWmBaseGlobal`] for how to get started with binding to the protocol global.
//!
//! Example usage may be found the project [examples].
//!
//! [XDG shell wayland protocol]: <https://wayland.app/protocols/xdg-shell>
//! [examples]: <https://github.com/gibbz00/cosplay/tree/main/examples>

mod wm_base;
pub use wm_base::{WmBaseHandle, WmHandlePingPong, XdgWmBaseGlobal};

mod toplevel;
pub use toplevel::{ToplevelConfigChange, ToplevelConfigSerial, ToplevelCreateError, ToplevelHandle, ToplevelState, ToplevelStateError};
