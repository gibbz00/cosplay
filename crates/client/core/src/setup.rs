use std::{marker::PhantomData, path::Path, sync::Arc};

use cosplay_codec::{ObjectId, WaylandMessageSink, WaylandMessageStream};
use cosplay_net::{WaylandUnixStreamReadHalf, WaylandUnixStreamWriteHalf};
use cosplay_protocols_wayland::{WL_DISPLAY_ID, wl_display::GetRegistry};

use crate::*;

type SocketWrite = WaylandMessageSink<WaylandUnixStreamWriteHalf>;
type SocketRead = WaylandMessageStream<WaylandUnixStreamReadHalf>;

/// See [`ClientSetup::setup`].
pub struct ClientSetup {}

/// Returned from [`ClientSetup::setup`]
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum ClientSetupError {
    #[error("Failed to resolve wayland socket path: {0}")]
    PathResolver(#[from] SocketPathError),
    #[error("Failed to connect to wayland unix socket: {0}")]
    Connect(std::io::Error),
    #[error("Failed to send first client request: {0}")]
    SendFirst(std::io::Error),
}

impl ClientSetup {
    /// Perform the wayland client setup procedure:
    ///
    /// * Resolves the server socket path using the steps described in [`SocketPath::resolve`].
    /// * Connects to server socket using [`cosplay_net::WaylandUnixStream::connect`].
    /// * Sends the initial `wl_display::get_registry` .
    /// * Sets up communication channels for the [`RegistryHandle`], the [`RequestQueue`], and the
    ///   [`EventMediator`],
    ///
    /// The setup function returns futures that need to be driven by the user, reason being that
    /// `cosplay` tries to be executor agnostic. More specifically, both request queue and event
    /// mediator are normally spawned immediately after setup as background tasks.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # async fn ex() -> Result<(), Box<dyn std::error::Error>> {
    /// let (request_queue, event_mediator, mut registry_handle, sync_handle) =
    ///     cosplay_core_client::ClientSetup::setup(None).await?;
    ///
    /// tokio::spawn(request_queue.run());
    /// tokio::spawn(event_mediator.run());
    ///
    /// // Sync roundtrip to ensure that all globals have been advertised.
    /// sync_handle.sync().await?;
    ///
    /// // `registry.bind()` can now be used to get handles for globals.
    /// # Ok(())
    /// # }
    /// ```
    pub async fn setup(path: Option<&Path>) -> Result<(RequestQueue, EventMediator, RegistryHandle, SyncHandle), ClientSetupError> {
        let (reader, mut writer) = Self::init_socket_halves(path)?;

        // Init ID pool.
        let (id_retriever, id_returner) = cosplay_agent::object_id_pool::create();
        // Skip first since it is for `wl_display`.
        id_retriever.try_next();
        let id_retriever = Arc::new(id_retriever);

        let (mediator_tx, mediator) = EventMediator::new(reader, id_returner);

        let registry_id = id_retriever
            .try_next()
            .expect("Exhausted all object IDs from a newly created ID pool");

        let (inbound_tx, inbound_rx) = tokio::sync::mpsc::unbounded_channel();

        mediator_tx
            .send(MediatorMessage::Register(registry_id, inbound_tx))
            .expect("Event mediator channel closed at startup.");

        // IMPROVEMENT: check for errors from server before passing the control over to the actors?
        writer
            .send_concrete(WL_DISPLAY_ID, GetRegistry { registry: ObjectId::new(registry_id) })
            .await
            .map_err(ClientSetupError::SendFirst)?;

        let (request_queue_tx, request_queue) = RequestQueue::new(writer);

        let object_handle = {
            let request_handle = RequestHandle {
                id: ObjectId::new(registry_id),
                // Assume one for now. Interface isn't frozen, but at the same time,
                // there isn't any way for the server to advertise its version?
                resolved_version: 1,
                id_retriever: id_retriever.clone(),
                mediator_tx: mediator_tx.clone(),
                request_queue_tx: request_queue_tx.clone(),
            };

            let event_handle = EventHandle { inbound_rx, interface_marker: PhantomData };

            ObjectHandle { request: request_handle, event: event_handle }
        };

        let registry_handle = RegistryHandle::new(object_handle);

        let sync_handle = SyncHandle::new(id_retriever, mediator_tx, request_queue_tx);

        Ok((request_queue, mediator, registry_handle, sync_handle))
    }

    fn init_socket_halves(path: Option<&Path>) -> Result<(SocketRead, SocketWrite), ClientSetupError> {
        let socket_path = SocketPath::resolve(path)?;

        let (socket_read, socket_write) = cosplay_net::WaylandUnixStream::connect(socket_path.as_ref())
            .map_err(ClientSetupError::Connect)?
            .into_split();

        let reader = WaylandMessageStream::new(socket_read);

        let writer = WaylandMessageSink::new(socket_write);

        Ok((reader, writer))
    }
}
