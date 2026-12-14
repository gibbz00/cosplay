// TEMP:
#![allow(missing_docs)]

//! # `cosplay-agent` - Common utilities shared between `cosplay-client` and `cosplay-server`.

pub mod agent_marker;
pub(crate) use agent_marker::{Agent, Client, Server};

pub mod object_id_pool;

pub mod geometry;

// TODO(refactor): move to a separate crate?
pub mod pixel_format;

pub mod misc {
    use cosplay_codec::*;
    use cosplay_protocols_wayland::wl_display::WlDisplay;

    pub const WL_DISPLAY_ID: ObjectId<WlDisplay> = ObjectId::new(OpaqueObjectId::new(1));
}
