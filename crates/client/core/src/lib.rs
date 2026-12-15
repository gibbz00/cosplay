//! # `cosplay-client-core`

mod setup;
pub use setup::{ClientSetup, ClientSetupError};

mod path;
pub use path::{SocketPath, SocketPathError};

mod actors;
pub use actors::*;

mod raw_handles;
pub use raw_handles::*;

mod base_handles;
pub use base_handles::*;
