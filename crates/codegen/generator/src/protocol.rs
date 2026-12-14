use cosplay_xml::Protocol;
use syn::parse_quote;

use crate::*;

pub struct ProtocolItem;

impl ProtocolItem {
    pub fn quote_file(protocol: Protocol, config: GeneratorConfig) -> syn::File {
        let Protocol { description, interfaces, .. } = protocol;

        let GeneratorConfig { prelude, external_interfaces, name_mappings } = &config;

        let description_comment = DocumentationItem::quote_inner(description.as_ref());

        let items = interfaces
            .into_iter()
            .map(|interface| InterfaceItem::quote(interface, InterfaceContext { external_interfaces, name_mappings }));

        parse_quote! {
            #prelude

            #description_comment

            #(#items)*
        }
    }
}
