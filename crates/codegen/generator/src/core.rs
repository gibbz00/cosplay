use cosplay_xml::Protocol;

use crate::*;

/// Use with [`Generator::run`].
pub struct Generator;

impl Generator {
    /// Convert a wayland protocol into Rust source code implementing `cosplay-codec`
    /// traits.
    pub fn run(protocol: Protocol, config: GeneratorConfig) -> String {
        let file = ProtocolItem::quote_file(protocol, config);
        prettyplease::unparse(&file)
    }
}
