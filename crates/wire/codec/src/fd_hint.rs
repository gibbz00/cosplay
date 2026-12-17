use std::{collections::HashMap, marker::PhantomData};

use crate::*;

type InterfaceName = &'static str;

/// Tells [`WaylandMessageStream::receive_opaque`] how many file descriptors to
/// take for a given message, without requiring the message to deserialized then
/// and there.
///
/// Usually implemented on an [`Interface`] where new all ne interface
/// objects are registered in [`FdHintMap::register`].
pub trait FdMessageHint<D: Direction> {
    /// Returns a [`ResolverFunction`] which can be stored in an [`FdHintMap`] using
    /// [`FdHintMap::register`].
    fn resolver() -> ResolverFunction;
}

/// Function which takes an op_code and returns the number of file
/// descriptors which should be found in the message.
///
/// Returns None if the op_code is not recognized.
pub type ResolverFunction = fn(u16) -> Option<u8>;

/// Maps object IDs and op_code to the number of file descriptors a message is expected to hold.
#[derive(Debug)]
pub struct FdHintMap<D> {
    direction_marker: PhantomData<D>,
    interface_map: HashMap<OpaqueObjectId, InterfaceName>,
    resolver_map: HashMap<InterfaceName, ResolverFunction>,
}

impl<D> FdHintMap<D> {
    pub(crate) fn new() -> Self {
        Self {
            direction_marker: PhantomData,
            interface_map: Default::default(),
            resolver_map: Default::default(),
        }
    }

    /// Query the map for the number of expected file descriptor arguments
    /// for a given object ID and op_code.
    ///
    /// Returns if the object_id has not been registered with [`Self::register`], or if the
    /// resolver provide a number of expected fd arguments for the provided op_code.
    pub fn query(&self, object_id: OpaqueObjectId, op_code: u16) -> Option<u8> {
        let interface = self.interface_map.get(&object_id)?;
        let resolver = self.resolver_map.get(interface)?;
        resolver(op_code)
    }

    /// Register a new object in the FdHintMap.
    ///
    /// This stores the object_id, the interface name, and a [`ResolverFunction`]
    /// for making [queries](Self::query) later on.
    pub fn register<I: Interface + FdMessageHint<D>>(&mut self, object_id: OpaqueObjectId)
    where
        D: Direction,
    {
        self.register_opaque(object_id, I::NAME, I::resolver());
    }

    /// Like [`Self::register`], but when a generic parameter can't be used.
    pub fn register_opaque(&mut self, object_id: OpaqueObjectId, interface_name: InterfaceName, resolver: ResolverFunction) {
        self.interface_map.insert(object_id, interface_name);
        self.resolver_map.insert(interface_name, resolver);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SomeInterface;

    impl Interface for SomeInterface {
        const FROZEN: bool = false;
        const NAME: &str = "wl_some";
        const VERSION: u32 = 1;
    }

    const OP_CODE: u16 = 456;
    const OP_CODE_OTHER: u16 = 789;

    impl FdMessageHint<Request> for SomeInterface {
        fn resolver() -> ResolverFunction {
            |op_code| match op_code {
                OP_CODE => Some(2),
                _ => None,
            }
        }
    }

    #[test]
    fn register_and_query() {
        let id = OpaqueObjectId(123);

        let mut map = FdHintMap::<Request>::new();

        assert!(map.query(id, OP_CODE).is_none());

        map.register::<SomeInterface>(id);

        assert_eq!(Some(2), map.query(id, OP_CODE));
        assert_eq!(None, map.query(id, OP_CODE_OTHER));
    }
}
