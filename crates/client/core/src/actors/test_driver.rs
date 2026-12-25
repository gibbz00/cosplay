//! Utilities for testing client functionality without the need of a dedicated Wayland server.

// TEMP:
#![allow(missing_docs)]

use std::{collections::HashMap, marker::PhantomData, sync::Arc};

use cosplay_agent::object_id_pool::ObjectIdReturner;
use cosplay_codec::{
    DecodeMessage, EncodeMessage, Event, FdMessageHint, Interface, Message, ObjectId, OpaqueMessage, OpaqueNewObjectId, OpaqueObjectId,
};
use cosplay_protocols_wayland::wl_registry::{Bind, WlRegistry};

use super::{event_mediator::MediatorRx, request_queue::RequestQueueRx};
use crate::*;

pub struct TestDriver {
    handle: ObjectHandle<WlRegistry>,
    // TEMP:
    _id_returner: ObjectIdReturner,
    mediator_rx: MediatorRx,
    pub request_queue_rx: RequestQueueRx,
    inbound_map: HashMap<OpaqueObjectId, ObjectHandleTx>,
}

impl Default for TestDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl TestDriver {
    pub fn new() -> Self {
        let (id_retriever, id_returner) = cosplay_agent::object_id_pool::create();

        // Bump past display id of 1.
        id_retriever.try_next().unwrap();

        let (mediator_tx, mediator_rx) = tokio::sync::mpsc::unbounded_channel();

        let (request_queue_tx, request_queue_rx) = tokio::sync::mpsc::unbounded_channel();

        let (inbound_tx, inbound_rx) = tokio::sync::mpsc::unbounded_channel();

        let opaque_id = OpaqueObjectId::new(1);
        let request_handle = RequestHandle {
            id: ObjectId::new(opaque_id),
            resolved_version: 1,
            id_retriever: Arc::new(id_retriever),
            mediator_tx,
            request_queue_tx,
        };

        let event_handle = EventHandle { inbound_rx, interface_marker: PhantomData };

        let registry = ObjectHandle { request: request_handle, event: event_handle };

        let inbound_map = HashMap::from_iter([(opaque_id, inbound_tx)]);

        Self {
            handle: registry,
            _id_returner: id_returner,
            mediator_rx,
            request_queue_rx,
            inbound_map,
        }
    }

    pub fn bind_raw<I: Interface + FdMessageHint<Event>>(&mut self) -> ObjectHandle<I> {
        self.bind_raw_with_version(I::VERSION)
    }

    pub fn bind_raw_with_version<I: Interface + FdMessageHint<Event>>(&mut self, version: u32) -> ObjectHandle<I> {
        let handle = self
            .handle
            .request
            .init_subobject_with_version(version, |new_id| Bind {
                name: 1,
                id: OpaqueNewObjectId {
                    interface_name: I::NAME.to_string(),
                    interface_version: version,
                    object_id: OpaqueObjectId::new(new_id.inner()),
                },
            })
            .unwrap();

        // Register subobject.
        self.tick_mediator();

        // Drain request for upcoming is_empty() assertions to work.
        self.request_queue_rx.try_recv().expect("No request sent for subobject creation.");

        handle
    }

    /// Handle any new mediator events. Notably inbound map registration.
    pub fn tick_mediator(&mut self) {
        let mediator_event = self
            .mediator_rx
            .try_recv()
            .expect("No mediator register event sent for subobject creation");

        match mediator_event {
            MediatorMessage::Register { object_id, object_handle_tx, .. } => {
                self.inbound_map.insert(object_id, object_handle_tx);
            }
        }
    }

    pub fn bind_global<H: GlobalHandle>(&mut self) -> H
    where
        H::Interface: Interface + FdMessageHint<Event>,
    {
        let raw_handle = self.bind_raw::<H::Interface>();
        H::from_raw(raw_handle)
    }

    pub fn send_event<M: Message + EncodeMessage>(&self, object_id: ObjectId<M::Interface>, message: M) {
        let opaque_message = OpaqueMessage::from_concrete(object_id, message);

        let channel_message = ObjectHandleMessage::Event(opaque_message);

        let inbound_tx = self
            .inbound_map
            .get(&object_id.as_opaque())
            .expect("Object not registered in inbound map.");

        inbound_tx.send(channel_message).expect("Object handle channel closed.");
    }

    pub fn send_error<I>(&self, object_id: ObjectId<I>, code: u32, message: impl Into<String>) {
        let channel_message = ObjectHandleMessage::Error { code, message: message.into() };

        let inbound_tx = self
            .inbound_map
            .get(&object_id.as_opaque())
            .expect("Object not registered in inbound map.");

        inbound_tx.send(channel_message).expect("Object handle channel closed.");
    }

    pub fn assert_queued_destructor_on_drop<M: Message + DecodeMessage, T>(&mut self, handle_id: ObjectId<M::Interface>, handle: T) {
        assert!(self.request_queue_rx.is_empty());

        drop(handle);

        self.assert_outbound_request::<M>(handle_id);
    }

    pub fn assert_outbound_request<M: Message + DecodeMessage>(&mut self, handle_id: ObjectId<M::Interface>) -> M {
        let opaque_request = self.request_queue_rx.try_recv().unwrap();

        assert!(opaque_request.matches::<M>(handle_id).is_ok());

        opaque_request.into_concrete().unwrap()
    }
}
