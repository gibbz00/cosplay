//! # `cosplay-agent`
//!
//!  Common utilities shared between cosplay client and server crates.

pub mod agent_marker;
pub(crate) use agent_marker::{Agent, Client, Server};

pub mod object_id_pool;

pub mod geometry;

// TODO(refactor): move to a separate crate?
pub mod pixel_format;
