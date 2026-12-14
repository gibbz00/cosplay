use std::marker::PhantomData;

/// Newtype wrapper around a u32.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OpaqueObjectId(pub(crate) u32);

impl OpaqueObjectId {
    /// Construct a new opaque object id.
    pub const fn new(inner: u32) -> Self {
        Self(inner)
    }

    /// Retrieve the raw object id identifier value.
    pub const fn inner(&self) -> u32 {
        self.0
    }
}

impl std::fmt::Display for OpaqueObjectId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// Wrapper around an [`OpaqueObjectId`] but with an interface type parameter assigned to it.
pub struct ObjectId<I> {
    pub(crate) inner: OpaqueObjectId,
    pub(crate) interface_marker: PhantomData<I>,
}

// WORKAROUND: avoid trait bounds on placed on I which comes with std derive.
mod id_derives {
    use super::ObjectId;

    impl<I> std::fmt::Debug for ObjectId<I> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("ObjectId")
                .field("inner", &self.inner)
                .field("interface_marker", &self.interface_marker)
                .finish()
        }
    }

    impl<I> Clone for ObjectId<I> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<I> Copy for ObjectId<I> {}

    impl<I> PartialEq for ObjectId<I> {
        fn eq(&self, other: &Self) -> bool {
            self.inner == other.inner && self.interface_marker == other.interface_marker
        }
    }

    impl<I> Eq for ObjectId<I> {}

    impl<I> std::hash::Hash for ObjectId<I> {
        fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
            self.inner.hash(state);
            self.interface_marker.hash(state);
        }
    }
}

impl<I> ObjectId<I> {
    /// Construct typed object id from an opaque identifier.
    pub const fn new(inner: OpaqueObjectId) -> Self {
        Self { inner, interface_marker: PhantomData }
    }

    /// Retrieve the raw object id identifier value.
    pub const fn inner(&self) -> u32 {
        self.inner.inner()
    }

    /// Create an opaque copy of self.
    pub const fn as_opaque(&self) -> OpaqueObjectId {
        self.inner
    }
}

/// `new_id` without a defined interface. Notably used in `wl_registry::bind`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub struct OpaqueNewObjectId {
    pub interface_name: String,
    pub interface_version: u32,
    pub object_id: OpaqueObjectId,
}

/// `new_id` message argument. Wraps an [`ObjectId<I>`].
pub struct NewObjectId<I>(pub(crate) ObjectId<I>);

impl<I> NewObjectId<I> {
    /// Construct a typed `new_id`.
    pub const fn new(inner: OpaqueObjectId) -> Self {
        Self(ObjectId::new(inner))
    }

    /// Retrieve the raw object id identifier value.
    pub const fn inner(&self) -> u32 {
        self.0.inner()
    }

    /// Promote a new_id to a regular [`ObjectId`]
    pub const fn promote(self) -> ObjectId<I> {
        self.0
    }
}

mod new_id_derives {
    use super::NewObjectId;

    impl<I> std::fmt::Debug for NewObjectId<I> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_tuple("NewObjectId").field(&self.0).finish()
        }
    }

    impl<I> Clone for NewObjectId<I> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<I> Copy for NewObjectId<I> {}

    impl<I> PartialEq for NewObjectId<I> {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }

    impl<I> Eq for NewObjectId<I> {}

    impl<I> std::hash::Hash for NewObjectId<I> {
        fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
            self.0.hash(state);
        }
    }
}
