use cosplay_codec::ObjectId;

use crate::*;

/// "Raw" object handle - Provides the base functionality for wrapping object specific
/// invariants.
///
/// Most wrappers should have a drop implementation which send the object's destructor request.
/// Easies way to go about this is to use a [`ScopedObjectHandle`].
///
/// This also ensures that the server sends a `wl_display::delete_id` event, which also allows the
/// event mediator to return the object's ID to the ID pool.
#[pin_project::pin_project]
pub struct ObjectHandle<I> {
    pub(crate) request: RequestHandle<I>,
    #[pin]
    pub(crate) event: EventHandle<I>,
}

// WORKAROUND: avoid Debug bounds on I which comes with std derive.
impl<I> std::fmt::Debug for ObjectHandle<I> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ObjectHandle")
            .field("request", &self.request)
            .field("event", &self.event)
            .finish()
    }
}

impl<I> ObjectHandle<I> {
    /// Retrieve the object's `ObjectId`.
    pub fn id(&self) -> ObjectId<I> {
        self.request.id
    }

    /// Return the version of object instance.
    ///
    /// This will be less than or equal to the interface version.
    pub fn resolved_version(&self) -> u32 {
        self.request.resolved_version
    }

    /// Get the request part of the object handle.
    pub fn request(&self) -> &RequestHandle<I> {
        &self.request
    }

    /// Get the event part of the object handle.
    pub fn event(&mut self) -> &mut EventHandle<I> {
        &mut self.event
    }

    /// Split self into separate request and event handles..
    pub fn into_split(self) -> (RequestHandle<I>, EventHandle<I>) {
        let Self { request, event } = self;
        (request, event)
    }
}
