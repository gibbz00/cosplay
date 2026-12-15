//! Small utility crate for producing `cosplay-codec` implementations from Wayland XML protocol
//! specifications.
//!
//! Each build script would normally need to manually pull in and hook together a config
//! deserializer (i.e. `toml`), [`cosplay_xml`], and finally [`cosplay_generator`].
//! `cosplay-scanner` wraps all of this in [`run()`].
//!
//! Note that some may alternatively prefer to manually invoke the pre-compiled cosplay-scanner-bin
//! CLI. This avoid the need to pull in this library's entire the dependency tree.
//!
//! ## Example
//!
//! In a `build.rs`:
//!
//! ```rust,no_run
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     println!("cargo::rerun-if-changed=build.rs");
//!     println!("cargo::rerun-if-changed=./input");
//!
//!     let src =
//!         cosplay_scanner::run("./input/protocol.xml", Some("./input/config.toml")).unwrap();
//!
//!     let out_dir = std::env::var_os("OUT_DIR").unwrap();
//!
//!     let dest_path = std::path::Path::new(&out_dir).join("generated.rs");
//!
//!     std::fs::write(dest_path, src).unwrap();
//!
//!     Ok(())
//! }
//! ```
//!
//! Then add the following to source file (e.g. lib.rs) within the crate.
//!
//! ```rust,ignore
//! include!(concat!(env!("OUT_DIR"), "/generated.rs"));
//! ```

use std::path::Path;

use anyhow::Context;

/// Returns the corresponding `cosplay-codec` integrated Rust source from the provided XML path.
///
/// Uses:
///
/// * `cosplay_xml` for deserializing the XML string contents at `xml_path`.
/// * `toml` for deserializing the TOML-formatted [GeneratorConfig] at `config_path`.
/// * `cosplay_generator` for generating the `cosplay-codec` implementations.
///
/// [GeneratorConfig]: [cosplay_generator::config::GeneratorConfig]
pub fn run(xml_path: impl AsRef<Path>, config_path: Option<impl AsRef<Path>>) -> anyhow::Result<String> {
    let xml_path = xml_path.as_ref();

    let protocol = {
        let xml = std::fs::read_to_string(xml_path).context(format!("Unable to read XML at {}.", xml_path.display()))?;
        cosplay_xml::Protocol::from_xml(&xml).context("Failed to deserialize XML.")?
    };

    let config = match config_path {
        Some(path) => {
            let config_str = std::fs::read_to_string(&path).context(format!("Unable to read config at {}.", path.as_ref().display()))?;
            toml::from_str(&config_str).context("Failed to deserialize config.")?
        }
        None => Default::default(),
    };

    let src = cosplay_generator::Generator::run(protocol, config);

    Ok(src)
}
