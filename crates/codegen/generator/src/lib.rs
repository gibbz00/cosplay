//! # `cosplay-generator`
//!
//! Generates `cosplay-codec` trait implementations from XML protocol definitions.
//!
//! ## Example
//!
//! Example build script which hooks together a config deserializer (i.e. `toml`), `cosplay_xml`,
//! and finally `cosplay_generator`.
//!
//! Note that some may alternatively prefer to manually invoke the pre-compiled cosplay-scanner
//! CLI. This avoid the need to pull in this library's entire the dependency tree.
//!
//! ```rust,no_run
//! // in build.rs
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     println!("cargo::rerun-if-changed=build.rs");
//!     println!("cargo::rerun-if-changed=./input");
//!
//!     let xml = std::fs::read_to_string("./input/protocol.xml").unwrap();
//!     let protocol = cosplay_xml::Protocol::from_xml(&xml).expect("Failed to deserialize XML.");
//!
//!     let toml = std::fs::read_to_string("./input/config.toml").unwrap();
//!     let config = toml::from_str(&toml).expect("Failed to deserialize config.");
//!
//!     let rust_string = cosplay_generator::Generator::run(protocol, config);
//!
//!     let out_dir = std::env::var_os("OUT_DIR").unwrap();
//!     let dest_path = std::path::Path::new(&out_dir).join("generated.rs");
//!
//!     std::fs::write(dest_path, rust_string).unwrap();
//!
//!     Ok(())
//! }
//!
//! // Then add a `include!(concat!(env!("OUT_DIR"), "/generated.rs"));` to any source file within the crate; e.g. lib.rs.
//! ```
//!
//! ## Features
//!
//! (None are enabled by default.)
//!
//! - `serde`: Implements `serde::de::Deserialize` for [`GeneratorConfig`].

mod core;
pub use core::Generator;

mod protocol;
pub(crate) use protocol::ProtocolItem;

mod interface;
pub(crate) use interface::{InterfaceContext, InterfaceItem};

mod message;
pub(crate) use message::{MessageContext, MessageItem, MessageType};

mod enumeration;
pub(crate) use enumeration::{EnumContext, EnumItem};

mod documentation;
pub(crate) use documentation::DocumentationItem;

mod identifier;
pub(crate) use identifier::IdentifierItem;

pub mod config;
pub(crate) use config::*;
