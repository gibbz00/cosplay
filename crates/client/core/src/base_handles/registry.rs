use cosplay_codec::{Event, FdMessageHint, Interface, OpaqueNewObjectId, OpaqueObjectId};
use cosplay_protocols_wayland::wl_registry::{self, WlRegistry, WlRegistryEvent};

use crate::*;

/// Intended be implemented for handles retrievable from [`RegistryHandle::bind`].
///
/// Such handles would normally encapulate invariants specific to [`Self::Interface`].
pub trait GlobalHandle {
    #[allow(missing_docs)]
    type Interface;

    /// Setup function for creating [`Self`] from a raw [`ObjectHandle`].
    fn from_raw(handle: ObjectHandle<Self::Interface>) -> Self;
}

/// Encapsulation of `wl_registry` returned from [`setup`].
///
/// Keeps track of all globals advertised through [`wl_registry::Global`] and
/// [`wl_registry::GlobalRemove`].
pub struct RegistryHandle {
    handle: ObjectHandle<WlRegistry>,
    registry_map: RegistryMap,
}

/// Returned from [`RegistryHandle::bind_raw`] and [`RegistryHandle::bind`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum BindError {
    #[error("Global not present in registry.")]
    NotRegistered,
    #[error("General request error: {0}")]
    Common(#[from] RequestError),
    #[error("Failed to retrieve object events: {0}")]
    Events(#[from] ObjectEventsError),
}

/// Returned from [`RegistryHandle::globals`]
#[derive(Debug)]
#[allow(missing_docs)]
pub struct RegistryItem<'a> {
    pub interface_name: &'a str,
    pub number_name: u32,
    pub server_version: u32,
}

impl RegistryHandle {
    pub(crate) fn new(handle: ObjectHandle<WlRegistry>) -> Self {
        Self { handle, registry_map: Default::default() }
    }

    /// List all globals which have so far been advertised by the compositor.
    pub fn globals(&mut self) -> Result<impl Iterator<Item = RegistryItem<'_>>, ObjectEventsError> {
        self.sync_map()?;

        Ok(self.registry_map.items())
    }

    /// Bind to a [`GlobalHandle`] wrapper `H`.
    ///
    /// These handles encapsulate common interface-specific logic. Users that
    /// want some more granular control over the bound object can instead use
    /// [`Self::bind_raw`].
    ///
    /// Both methods require that the server has adverstised the global
    /// through [`wl_registry::Global`]. As such, it is often a good idea
    /// to call [`SyncHandle::sync`] after before the first bind. Attempting
    /// to bind to globals which have yet to be advertised results in a
    /// [`BindError::NotRegistered`] error being returned.
    ///
    /// `bind()` selects the "first" global object the registry finds for a
    /// given interface. For most interfaces, only one global instance can be
    /// expected. But others such `wl_output` may have multiple. Those which
    /// want to enumerate and select a given global to bind to should instead
    /// use [`Self::bind_numbered`].
    pub fn bind<H: GlobalHandle>(&mut self) -> Result<H, BindError>
    where
        H::Interface: Interface + FdMessageHint<Event>,
    {
        self.bind_raw::<H::Interface>().map(H::from_raw)
    }

    /// See [`Self::bind`] for an introduction and [`Self::bind_raw_numbered`] for an example.
    pub fn bind_numbered<H: GlobalHandle>(&mut self, number_name: u32) -> Result<H, BindError>
    where
        H::Interface: Interface + FdMessageHint<Event>,
    {
        self.bind_raw_numbered::<H::Interface>(number_name).map(H::from_raw)
    }

    /// Create a raw [`ObjectHandle`] for a registered global instance of `I`.
    ///
    /// Many object will have wrappers, (just like RegistryHandle is a wrapper
    /// for `ObjectHandle<WlRegistry>`), for encapsulating interface-specific
    /// logic. Such globals can instead be bound by using [`Self::bind`].
    pub fn bind_raw<I: Interface + FdMessageHint<Event>>(&mut self) -> Result<ObjectHandle<I>, BindError> {
        self.sync_map()?;

        let (number, entry) = self.registry_map.get_first::<I>().ok_or(BindError::NotRegistered)?;
        self.bind_entry(number, entry.server_version)
    }

    /// Bind to a specific number for registered global.
    ///
    /// Active numbers for a give interface can be retrieved with [`Self::find_numbers`].
    ///
    /// # Example
    /// ```rust,no_run
    /// use cosplay_client_core::RegistryHandle;
    /// use cosplay_protocols_wayland::wl_output::WlOutput;
    ///
    /// fn ex(registry_handle: &mut RegistryHandle) {
    ///     let outputs = registry_handle
    ///         .find_numbers::<WlOutput>()
    ///         .expect("Failed to sync globals.");
    ///
    ///     let first = *outputs.first().expect("At least one output.");
    ///
    ///     let output_handle = registry_handle
    ///         .bind_raw_numbered::<WlOutput>(first)
    ///         .expect("Failed to bind to bind wl_output global.");
    /// }
    /// ```
    pub fn bind_raw_numbered<I: Interface + FdMessageHint<Event>>(&mut self, number_name: u32) -> Result<ObjectHandle<I>, BindError> {
        self.sync_map()?;

        let entry = self.registry_map.get_numbered::<I>(number_name).ok_or(BindError::NotRegistered)?;
        self.bind_entry(number_name, entry.server_version)
    }

    /// Returns assigned numbers registered globals for a given interface.
    ///
    /// Use to call [`Self::bind_numbered`] and [`Self::bind_raw_numbered`].
    pub fn find_numbers<I: Interface>(&mut self) -> Result<Vec<u32>, ObjectEventsError> {
        self.sync_map()?;

        let numbers = self.registry_map.find_numbers::<I>();

        Ok(numbers)
    }

    fn sync_map(&mut self) -> Result<(), ObjectEventsError> {
        // Make sure that map is up to date.
        for inbound_result in self.handle.event.iter() {
            match inbound_result? {
                WlRegistryEvent::Global(global) => {
                    self.registry_map.register(global);
                }
                WlRegistryEvent::GlobalRemove(global_remove) => {
                    self.registry_map.remove(global_remove);
                }
            }
        }

        Ok(())
    }

    fn bind_entry<I: Interface + FdMessageHint<Event>>(
        &mut self,
        number_name: u32,
        server_version: u32,
    ) -> Result<ObjectHandle<I>, BindError> {
        let resolved_version = std::cmp::min(server_version, I::VERSION);

        let interface_name = I::NAME.to_string();

        let sub_object = self
            .handle
            .request
            .init_subobject_with_version(resolved_version, |new_id| wl_registry::Bind {
                name: number_name,
                id: OpaqueNewObjectId {
                    interface_name,
                    interface_version: resolved_version,
                    object_id: OpaqueObjectId::new(new_id.inner()),
                },
            })?;

        Ok(sub_object)
    }
}

// TODO:
// impl Drop {
//     fn drop() {
//         // If wl_fixes exists in registry map, send wl_fixes.destroy_registry()
//     }
// }
//

mod map {
    use std::collections::{HashMap, hash_map::Entry};

    use cosplay_codec::Interface;
    use cosplay_protocols_wayland::wl_registry::{Global, GlobalRemove};

    #[derive(Default)]
    pub(crate) struct RegistryMap {
        // interface -> number (name) -> entry
        inner: HashMap<String, HashMap<u32, RegistryEntry>>,
    }

    #[derive(Debug, PartialEq, Clone, Copy)]
    pub(crate) struct RegistryEntry {
        pub(crate) server_version: u32,
    }

    impl RegistryMap {
        pub fn register(&mut self, global: Global) {
            let Global { name, interface, version } = global;

            tracing::debug!(
                number_name = name,
                inferace_name = interface,
                server_version = version,
                "Registering new global."
            );

            let entry = RegistryEntry { server_version: version };

            match self.inner.entry(interface) {
                Entry::Occupied(mut occupied) => {
                    occupied.get_mut().insert(name, entry);
                }
                Entry::Vacant(vacant) => {
                    let inner = HashMap::from_iter([(name, entry)]);
                    vacant.insert(inner);
                }
            }
        }

        pub fn remove(&mut self, global_remove: GlobalRemove) -> Option<RegistryEntry> {
            tracing::debug!(number_name = global_remove.name, "Removing global.");

            for inner in self.inner.values_mut() {
                if let Some(removed_entry) = inner.remove(&global_remove.name) {
                    return Some(removed_entry);
                }
            }

            None
        }

        pub fn get_first<I: Interface>(&self) -> Option<(u32, RegistryEntry)> {
            self.inner.get(I::NAME)?.iter().next().map(|(number, entry)| (*number, *entry))
        }

        pub fn get_numbered<I: Interface>(&self, number: u32) -> Option<RegistryEntry> {
            self.inner.get(I::NAME)?.get(&number).copied()
        }

        pub fn find_numbers<I: Interface>(&self) -> Vec<u32> {
            self.inner
                .get(I::NAME)
                .map(|inner| inner.keys().copied().collect())
                .unwrap_or_default()
        }

        pub fn items(&self) -> impl Iterator<Item = super::RegistryItem<'_>> {
            self.inner.iter().flat_map(|(interface_name, value)| {
                value.iter().map(|(number_name, entry)| super::RegistryItem {
                    interface_name,
                    number_name: *number_name,
                    server_version: entry.server_version,
                })
            })
        }
    }

    #[cfg(test)]
    mod tests {
        use cosplay_protocols_wayland::wl_shm::WlShm;

        use super::*;

        fn mock_entry() -> RegistryEntry {
            RegistryEntry { server_version: 456 }
        }

        fn mock_global() -> Global {
            Global { name: 123, interface: WlShm::NAME.to_string(), version: 456 }
        }

        fn mock_global_remove() -> GlobalRemove {
            GlobalRemove { name: 123 }
        }

        #[test]
        fn register() {
            let mut map = RegistryMap::default();

            assert!(map.get_first::<WlShm>().is_none());

            map.register(mock_global());

            let (_, stored) = map.get_first::<WlShm>().unwrap();

            let expected = mock_entry();

            assert_eq!(expected, stored);
        }

        #[test]
        fn remove() {
            let mut map = RegistryMap::default();

            assert!(map.remove(mock_global_remove()).is_none());

            map.register(mock_global());

            assert!(!map.inner.get(WlShm::NAME).unwrap().is_empty());

            let removed = map.remove(mock_global_remove()).unwrap();

            assert!(map.inner.get(WlShm::NAME).unwrap().is_empty());

            let expected = mock_entry();

            assert_eq!(expected, removed);
        }
    }
}
pub(super) use map::RegistryMap;
