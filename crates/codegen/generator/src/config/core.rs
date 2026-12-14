use crate::*;

/// Configuration for modifying generator output.
#[derive(Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct GeneratorConfig {
    /// Prepend the generated output with an arbitrary string.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "deserialize_prelude"))]
    pub prelude: Option<syn::File>,

    /// Register crate paths for external interfaces.
    #[cfg_attr(feature = "serde", serde(default))]
    pub external_interfaces: ExternalInterfaces,

    /// Modify generated item names.
    #[cfg_attr(feature = "serde", serde(default))]
    pub name_mappings: NameMappings,
}

#[cfg(feature = "serde")]
fn deserialize_prelude<'de, D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Option<syn::File>, D::Error> {
    use serde::Deserialize;

    Option::<String>::deserialize(deserializer)?
        .as_deref()
        .map(syn::parse_str)
        .transpose()
        .map_err(|err| serde::de::Error::custom(format!("Failed to deserialize prelude: {err}")))
}
