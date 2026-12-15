//! Handle wrappers for `xdg-shell::wm_base`.

use std::sync::Arc;

use cosplay_client_core::*;
use cosplay_client_wayland::compositor::{CompositorHandle, Empty};
use cosplay_protocols_xdg_shell::xdg_wm_base::{Ping, Pong, XdgWmBase, XdgWmBaseEvent};

use crate::*;

/// Used to retrieve a handle from [`RegistryHandle::bind`].
///
/// Bind creates both a handle ([`XdgWmBaseGlobal`]) and an async task ([`WmHandlePingPong`]) for
/// running the ping-pong requests. These are retrieved using [`XdgWmBaseGlobal::into_parts`].
///
/// # Example
/// ```rust,no_run
/// # use cosplay_client_xdg_shell::XdgWmBaseGlobal;
/// async fn create_wm_base(registry_handle: &mut cosplay_client_core::RegistryHandle) {
///     let (wm_base_handle, ping_pong_task) = registry_handle
///         .bind::<XdgWmBaseGlobal>()
///         .expect("Failed to bind xdg_wm_base global.")
///         .into_parts();
///
///     tokio::spawn(ping_pong_task.run());
///
///     // Do whatever with `wm_base_handle`...
/// }
/// ```
pub struct XdgWmBaseGlobal {
    handle: WmBaseHandle,
    task: WmHandlePingPong,
}

impl GlobalHandle for XdgWmBaseGlobal {
    type Interface = XdgWmBase;

    fn from_raw(handle: ObjectHandle<Self::Interface>) -> Self {
        let (request_handle, event_handle) = handle.into_split();

        let request_handle = Arc::new(request_handle);

        let handle = WmBaseHandle { request_handle: request_handle.clone() };

        let task = WmHandlePingPong { request_handle, event_handle };

        Self { handle, task }
    }
}

impl XdgWmBaseGlobal {
    /// Split the global into the handle and the task components.
    pub fn into_parts(self) -> (WmBaseHandle, WmHandlePingPong) {
        let Self { handle, task } = self;
        (handle, task)
    }
}

/// Handle to a `xdg_wm_base` instance. Created from a [`XdgWmBaseGlobal`].
pub struct WmBaseHandle {
    // FIXME: Graceful destructor request: "Destroying a bound xdg_wm_base object while there are
    // surfaces still alive created by this xdg_wm_base object instance is illegal and will result
    // in a defunct_surfaces error."
    pub(super) request_handle: Arc<RequestHandle<XdgWmBase>>,
}

impl WmBaseHandle {
    /// Create a new [`ToplevelHandle`] instance.
    ///
    /// This takes care of all the intermediary surface the setup intricates.
    pub async fn create_toplevel(&self, compositor: &CompositorHandle) -> Result<ToplevelHandle<Empty>, ToplevelCreateError> {
        ToplevelHandle::new(self, compositor).await
    }
}

/// Actor responsible for responding to [`Ping`] events with [`Pong`] requests.
///
/// The task is created [`XdgWmBaseGlobal`], but won't process anything until
/// [`WmHandlePingPong::run`] is called.
pub struct WmHandlePingPong {
    request_handle: Arc<RequestHandle<XdgWmBase>>,
    event_handle: EventHandle<XdgWmBase>,
}

impl WmHandlePingPong {
    /// Begin processing ping events.
    pub async fn run(mut self) {
        loop {
            match self.event_handle.recv().await {
                Ok(XdgWmBaseEvent::Ping(Ping { serial })) => {
                    tracing::debug!(serial, "Received ping request. Returning pong.");

                    if self.request_handle.enqueue(Pong { serial }).is_err() {
                        tracing::info!("Request channel closed. Aborting");
                        return;
                    }
                }
                Err(error) => match error {
                    ObjectEventsError::MediatorDown => {
                        tracing::info!("Event channel closed. Aborting.");
                        break;
                    }
                    ObjectEventsError::Convert(error) => {
                        tracing::error!(%error, "Failed to deserialize inbound event.");
                    }
                    ObjectEventsError::ErrorEvent { code, message } => {
                        tracing::warn!(code, message, "Received unhandled error event.");
                    }
                },
            }
        }
    }
}
