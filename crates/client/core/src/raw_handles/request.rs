use std::{marker::PhantomData, sync::Arc};

use cosplay_agent::object_id_pool::ObjectIdRetriever;
use cosplay_codec::{EncodeMessage, Event, FdMessageHint, Interface, Message, ObjectId, OpaqueMessage};
use cosplay_protocols_wayland::wl_callback::WlCallback;

use crate::*;

/// The request part of an [`ObjectHandle`]
pub struct RequestHandle<I> {
    pub(crate) id: ObjectId<I>,
    pub(crate) resolved_version: u32,
    pub(crate) id_retriever: Arc<ObjectIdRetriever<cosplay_agent::agent_marker::Client>>,
    pub(crate) mediator_tx: MediatorTx,
    pub(crate) request_queue_tx: RequestQueueTx,
}

// WORKAROUND: avoid Debug bounds on I which comes with std derive.
impl<I> std::fmt::Debug for RequestHandle<I> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RequestHandle")
            .field("id", &self.id)
            .field("resolved_version", &self.resolved_version)
            .field("id_retriever", &self.id_retriever)
            .field("mediator_tx", &self.mediator_tx)
            .field("request_queue_tx", &self.request_queue_tx)
            .finish()
    }
}

/// Common request errors.
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum RequestError {
    #[error("Failed to allocate a new object ID. No ID available.")]
    NoIdAvailable,
    #[error("Failed to communicate with event mediator.")]
    MediatorDown,
    #[error("Request channel dropped.")]
    RequestQueueDown,
}

impl<I> RequestHandle<I> {
    /// Enqueue a request to the [`RequestQueue`].
    pub fn enqueue<M: Message<Interface = I> + EncodeMessage>(&self, message: M) -> Result<(), RequestError> {
        self.request_queue_tx
            .send(OpaqueMessage::from_concrete(self.id, message))
            // IMPROVEMENT: return message object back?
            .map_err(|_| RequestError::RequestQueueDown)
    }

    /// Create a wl_callback object.
    pub fn init_callback<M: Message<Interface = I> + EncodeMessage>(
        &self,
        create_request: impl FnOnce(ObjectId<WlCallback>) -> M,
    ) -> Result<CallbackHandle, RequestError> {
        self.init_subobject(create_request).map(CallbackHandle::new)
    }

    /// Create a subobject of the current object to which this request handle belongs to.
    pub fn init_subobject<M: Message<Interface = I> + EncodeMessage, J: Interface + FdMessageHint<Event>>(
        &self,
        create_request: impl FnOnce(ObjectId<J>) -> M,
    ) -> Result<ObjectHandle<J>, RequestError> {
        let subobject_version = match J::FROZEN {
            true => J::VERSION,
            false => self.resolved_version,
        };

        self.init_subobject_with_version(subobject_version, create_request)
    }

    /// Only for when an object has been created by the server, but where it remains to be
    /// registered with the mediator.
    ///
    /// Returns `None` if the mediator channel is closed.
    pub fn register_object<J: Interface + FdMessageHint<Event>>(&self, id: ObjectId<J>, resolved_version: u32) -> Option<ObjectHandle<J>> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();

        self.mediator_tx
            .send(MediatorMessage::Register {
                object_id: id.as_opaque(),
                interface_name: J::NAME,
                fd_resolver: J::resolver(),
                object_handle_tx: tx,
            })
            .ok()?;

        let request_handle = RequestHandle {
            id,
            resolved_version,
            id_retriever: self.id_retriever.clone(),
            mediator_tx: self.mediator_tx.clone(),
            request_queue_tx: self.request_queue_tx.clone(),
        };

        let event_handle = EventHandle { inbound_rx: rx, interface_marker: PhantomData };

        let object_handle = ObjectHandle { request: request_handle, event: event_handle };

        Some(object_handle)
    }

    pub(crate) fn init_subobject_with_version<M: Message<Interface = I> + EncodeMessage, J: Interface + FdMessageHint<Event>>(
        &self,
        resolved_version: u32,
        create_request: impl FnOnce(ObjectId<J>) -> M,
    ) -> Result<ObjectHandle<J>, RequestError> {
        let new_id = self.id_retriever.try_next().ok_or(RequestError::NoIdAvailable)?;

        tracing::trace!(parent_id = self.id.inner(), %new_id, "Creating a new subject.");

        let new_id = ObjectId::new(new_id);

        // NOTE: Send register object to mediator **before** sending the request
        // over the request queue in order to avoid having a data race in which
        // the mediator drops unmapped events.
        let object_handle = self.register_object(new_id, resolved_version).ok_or(RequestError::MediatorDown)?;

        // IMPROVEMENT: Return id to pool if send to mediator or request queue fails?
        // However, there isn't much to do anyways if either channel is closed...
        self.enqueue(create_request(new_id))?;

        Ok(object_handle)
    }
}
