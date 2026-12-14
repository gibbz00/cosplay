//! # `cosplay-xdg-shell-client` - Client handle wrappers for working with `cosplay-protocols-xdg-shell`.

mod wm_base;
pub use wm_base::{WmBaseHandle, WmHandlePingPong, XdgWmBaseGlobal};

mod toplevel;
pub use toplevel::{ToplevelConfigChange, ToplevelConfigSerial, ToplevelCreateError, ToplevelHandle, ToplevelState, ToplevelStateError};
