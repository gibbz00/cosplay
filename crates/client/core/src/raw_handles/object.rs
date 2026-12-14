use cosplay_codec::{ObjectId, OpaqueMessage};

use crate::*;

// # Lifecycle management
//
// ## Removal
//
// Most objects should have a drop implementation which sends the object's destructor request. This
// ensures that the server sends a `wl_display::delete_id` event, which in turn allows the event
// mediator to return the ID to the object ID pool.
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

pub enum ObjectHandleMessage {
    Event(OpaqueMessage),
    Error { code: u32, message: String },
}

pub type ObjectHandleTx = tokio::sync::mpsc::UnboundedSender<ObjectHandleMessage>;
pub type ObjectHandleRx = tokio::sync::mpsc::UnboundedReceiver<ObjectHandleMessage>;

impl<I> ObjectHandle<I> {
    pub fn id(&self) -> ObjectId<I> {
        self.request.id
    }

    pub fn request(&self) -> &RequestHandle<I> {
        &self.request
    }

    pub fn event(&mut self) -> &mut EventHandle<I> {
        &mut self.event
    }

    pub fn into_split(self) -> (RequestHandle<I>, EventHandle<I>) {
        let Self { request, event } = self;
        (request, event)
    }
}
