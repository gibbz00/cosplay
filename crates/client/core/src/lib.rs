//! # `cosplay-client-core`
//!
//! Base library for setting up the core client runtime, more info proded at [setup],
//! [EventMediator] and [RequestQueue].
//!
//! [ObjectHandle]s created from this library are fairly low-level. Crates such as
//! `cosplay-client-wayland` and `cosplay-client-xdg-shell` exist to bridge this gap.
//!
//! # Example
//!
//! Basic client setup. Make sure to also checkout the project [examples].
//!
//! ```rust,no_run
//! # async fn temp() -> Result<(), Box<dyn std::error::Error>> {
//! let (request_queue, event_mediator, mut registry_handle, sync_handle) =
//!     cosplay_client_core::setup(None).await?;
//!
//! tokio::spawn(request_queue.run());
//! tokio::spawn(event_mediator.run());
//!
//! sync_handle.sync().await?;
//!
//! # Ok(())
//! # }
//! ```
//!
//! [examples]: <https://github.com/gibbz00/cosplay/tree/main/examples>

mod setup;
pub use setup::{ClientSetupError, setup};

mod path;
pub use path::{SocketPath, SocketPathError};

mod actors;
pub use actors::*;

mod raw_handles;
pub use raw_handles::*;

mod base_handles;
pub use base_handles::*;
