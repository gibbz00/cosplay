use std::{collections::HashSet, hash::Hash};

use cosplay_agent::geometry::Dimensions;
use cosplay_client_core::{ObjectEventsError, RequestError, ScopedObjectHandle};
use cosplay_client_wayland::{
    buffer::{Available, Buffer, Committed},
    compositor::{CompositorHandle, Empty, Pending, SurfaceHandle},
    seat::SeatHandle,
};
use cosplay_codec::Enumeration;
use cosplay_protocols_xdg_shell::{
    xdg_surface::{self, XdgSurface, XdgSurfaceEvent},
    xdg_toplevel::{self, XdgToplevel, XdgToplevelEvent},
    xdg_wm_base::GetXdgSurface,
};

use crate::*;

/// Handle to both a `xdg-shell::top_level` and a `xdg_surface`.
///
/// Created from [`WmBaseHandle::create_toplevel`].
pub struct ToplevelHandle<S> {
    // NB: Field order matters! xdg_toplevel needs to be dropped before xdg_surface.
    toplevel: ScopedObjectHandle<XdgToplevel>,
    xdg_surface: ScopedObjectHandle<XdgSurface>,
    wayland_surface: SurfaceHandle<S>,
}

impl<S> AsRef<SurfaceHandle<S>> for ToplevelHandle<S> {
    fn as_ref(&self) -> &SurfaceHandle<S> {
        &self.wayland_surface
    }
}

/// Returned from [`WmBaseHandle::create_toplevel`]
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum ToplevelCreateError {
    #[error("Failed to synchronize toplevel surface configuration: {0}")]
    Sync(#[from] ToplevelStateError),
    #[error("Failed to encqueue request.")]
    Request(#[from] RequestError),
    #[error("Failed to receive inbound event: {0}")]
    Event(#[from] ObjectEventsError),
    #[error("Server requested the toplevel to be closed.")]
    Close,
}

impl<S> ToplevelHandle<S> {
    /// Initiate an interactive [`xdg_toplevel::Move`].
    // TODO: Can it be assumed that moves are allowed regardless of surface state?
    pub fn interactive_move(
        &self,
        seat: &SeatHandle,
        // IMPROVEMENT: Newtype around serial?
        serial: u32,
    ) -> Result<(), RequestError> {
        self.toplevel.request().enqueue(xdg_toplevel::Move { seat: seat.id(), serial })
    }
}

impl ToplevelHandle<Empty> {
    pub(super) async fn new(base_handle: &WmBaseHandle, compositor_handle: &CompositorHandle) -> Result<Self, ToplevelCreateError> {
        // IMPROVEMENT: log and improve error messaging?

        // Encapsulated surface creation in order to prevent users from passing
        // a surface that has a a role or a buffer already attached.
        //
        // - "A role must be assigned before any other requests are made to the xdg_surface object."
        // - "Creating an xdg_surface from a wl_surface which has a buffer attached or committed is
        //   a client error."
        let wayland_surface = compositor_handle.create_surface()?;

        let xdg_surface = base_handle
            .request_handle
            .init_subobject(|id| GetXdgSurface { id, surface: wayland_surface.id() })?;

        let toplevel = xdg_surface.request().init_subobject(|id| xdg_surface::GetToplevel { id })?;

        // "After creating a role-specific object and setting it up (e.g. by sending the title, app
        // ID, size constraints, parent, etc), the client must perform an initial commit without any
        // buffer attached."
        wayland_surface.commit()?;

        let mut this = Self {
            wayland_surface,
            xdg_surface: xdg_surface.into(),
            toplevel: toplevel.into(),
        };

        // "The client must acknowledge it [xdg_surface.configure] and is then
        // allowed to attach a buffer to map the surface."
        match this.next_state().await? {
            ToplevelState::ShouldClose => Err(ToplevelCreateError::Close),
            ToplevelState::Configure { serial, .. } => {
                // IMPROVEMENT: Include received configure state in return?
                // Currently dismissed since some servers, i.e. Sway only seems
                // to send any meaningful changes until after the first buffer
                // is attached and committed.

                this.xdg_surface.request().enqueue(xdg_surface::AckConfigure { serial: serial.0 })?;

                Ok(this)
            }
        }
    }

    /// Attach a buffer to the internally held wl_surface using
    /// [`cosplay_protocols_wayland::wl_surface::Attach`].
    pub fn attach<M>(self, buffer: Option<Buffer<Available, M>>) -> Result<ToplevelHandle<Pending<M>>, RequestError> {
        let Self { wayland_surface: wayland_surface_handle, toplevel, xdg_surface } = self;

        let wayland_surface_handle = wayland_surface_handle.attach(buffer)?;

        Ok(ToplevelHandle { wayland_surface: wayland_surface_handle, toplevel, xdg_surface })
    }
}

impl<M> ToplevelHandle<Pending<M>> {
    /// Commit the attached buffer to the internally held wl_surface using
    /// [`cosplay_protocols_wayland::wl_surface::Commit`].
    #[expect(clippy::type_complexity)]
    pub fn commit(self) -> Result<(ToplevelHandle<Empty>, Option<Buffer<Committed, M>>), RequestError> {
        let Self { wayland_surface: wayland_surface_handle, toplevel, xdg_surface } = self;

        let (surface, buffer) = wayland_surface_handle.commit()?;

        let this = ToplevelHandle { wayland_surface: surface, toplevel, xdg_surface };

        Ok((this, buffer))
    }
}

/// Returned from [`ToplevelHandle::try_next_state`] and [``ToplevelHandle::next_state``]
#[derive(Debug)]
#[allow(missing_docs)]
pub enum ToplevelState {
    ShouldClose,
    Configure {
        serial: ToplevelConfigSerial,
        change: ToplevelConfigChange,
    },
}

/// From `xdg_surface::configure`.
///
/// Used acknowledge the configuration hint with a corresponding [`ToplevelHandle::ack_configure`].
///
/// Newtype wrapper which does intentionally not implement Clone nor Copy as
/// a means to avoid reuse. "It is an error to issue multiple ack_configure
/// requests referencing a serial from the same configure"
#[derive(Debug)]
pub struct ToplevelConfigSerial(u32);

/// Part of [`ToplevelState`] changes.
#[derive(Debug, Default, PartialEq)]
pub struct ToplevelConfigChange {
    /// From `xdg_toplevel::configure_bounds`
    ///
    /// Can for example be used the recommended size passed to `wl_shm_pool`.
    pub bounds_hint: Option<Dimensions>,
    /// From `xdg_toplevel::configure`
    ///
    /// Recommended surface size.
    pub size_hint: Option<Dimensions>,
    /// From `xdg_toplevel::configure`
    pub states: HashSet<xdg_toplevel::State>,
    /// From `xdg_toplevel::wm_capabilities`
    pub capabilities: HashSet<xdg_toplevel::WmCapability>,
}

/// Error returned from [`ToplevelHandle::try_next_state`] and [``ToplevelHandle::next_state``].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum ToplevelStateError {
    #[error("Failed to convert the provided width {0} or height {1} into an u16.")]
    IntegerOverflow(i32, i32),
    #[error("Failed to process object event: {0}")]
    Event(#[from] ObjectEventsError),
}

impl<S> ToplevelHandle<S> {
    /// Set the title for this top level window. Forwards [`xdg_toplevel::SetTitle`].
    pub fn set_title(&self, title: impl Into<String>) -> Result<(), RequestError> {
        self.toplevel.request().enqueue(xdg_toplevel::SetTitle { title: title.into() })
    }

    /// Set the application id for this top level window. Forwards [`xdg_toplevel::SetAppId`].
    pub fn set_app_id(&self, app_id: impl Into<String>) -> Result<(), RequestError> {
        self.toplevel.request().enqueue(xdg_toplevel::SetAppId { app_id: app_id.into() })
    }

    /// Acknowledge a [`ToplevelState::Configure`] event.
    ///
    /// See [`xdg_surface::AckConfigure`] for more.
    pub fn ack_configure(&self, serial: ToplevelConfigSerial) -> Result<(), RequestError> {
        self.xdg_surface.request().enqueue(xdg_surface::AckConfigure { serial: serial.0 })
    }

    /// Will only wait if config context events have been received, but not the final
    /// `xdg_surface::configure`.
    pub async fn try_next_state(&mut self) -> Result<Option<ToplevelState>, ToplevelStateError> {
        self.next_state_impl(false).await
    }

    /// Wait until the next `xdg_toplevel::close` or `xdg_surface::configure` is received.
    pub async fn next_state(&mut self) -> Result<ToplevelState, ToplevelStateError> {
        self.next_state_impl(true)
            .await
            .map(|sync| sync.expect("Impl did not wait for xdg_surface.configure."))
    }

    // FIXME: This function missing some proper unit testing in regards to:
    // - Respective fields are populated into ToplevelState.
    // - None if no serial is returned without any context.
    // - Blocks if context events are sent, but no xdg_configure (waits for surface.configure sync
    //   call raced with events).
    // - Makes sure that new context can still be received whilst waiting for the final xdg_surface
    //   configure.
    // - Returns only the newest state (overwrites old events, including serial).
    async fn next_state_impl(&mut self, force_sync: bool) -> Result<Option<ToplevelState>, ToplevelStateError> {
        let mut config_serial = None;
        let mut config_change = ToplevelConfigChange::default();
        let mut received_config_change = false;

        // TODO: Drain wl_surface and check for:
        // - wl_surface.preferred_buffer_scale?
        // - wl_surface.preferred_buffer_transform?

        for inbound_result in self.toplevel.event().iter() {
            if process_inbound(inbound_result?, &mut config_change)? {
                return Ok(Some(ToplevelState::ShouldClose));
            }

            received_config_change = true;
        }

        for inbound_result in self.xdg_surface.event().iter() {
            config_serial = Some(extract_serial(inbound_result?));
        }

        let sync = match config_serial {
            Some(serial) => Some(ToplevelState::Configure { serial, change: config_change }),
            // Check also that config changes were received but no xdg_surface.configure.
            // Can happen if `sync_config()` raced with event forward from server. Wait
            // therefore for it to arrive.
            //
            // Not enough to check if config_change != Default::default() since some
            // config events set the default values.
            None if received_config_change || force_sync => {
                // NB: Biased tokio select required in case more configure context
                // events arrive before the final xdg_surface.configure.
                loop {
                    tokio::select! {
                        biased;

                        xdg_toplevel_event = self.toplevel.event().recv() => {
                            if process_inbound(xdg_toplevel_event?, &mut config_change)? {
                                return Ok(Some(ToplevelState::ShouldClose));
                            }
                        }

                        xdg_surface_event = self.xdg_surface.event().recv() => {
                            let serial = xdg_surface_event.map(extract_serial)?;
                            break Some(ToplevelState::Configure { serial, change: config_change });
                        }
                    }
                }
            }
            None => None,
        };

        return Ok(sync);

        fn process_inbound(event: XdgToplevelEvent, config_change: &mut ToplevelConfigChange) -> Result<bool, ToplevelStateError> {
            match event {
                XdgToplevelEvent::Close(_) => return Ok(true),
                XdgToplevelEvent::Configure(cosplay_protocols_xdg_shell::xdg_toplevel::Configure { width, height, states }) => {
                    config_change.size_hint = new_dimensions(width, height)?;

                    // Assuming it's the same as how capabilities should be parsed.
                    //
                    // Not associating enum repr as part of the enum declaration feels
                    // like such an oversight. Sigh.
                    config_change.states = parse_enum_array(states);
                }
                XdgToplevelEvent::ConfigureBounds(xdg_toplevel::ConfigureBounds { width, height }) => {
                    config_change.bounds_hint = new_dimensions(width, height)?;
                }
                XdgToplevelEvent::WmCapabilities(xdg_toplevel::WmCapabilities { capabilities }) => {
                    config_change.capabilities = parse_enum_array(capabilities);
                }
            }

            Ok(false)
        }

        // For size hint: "If the width or height arguments are zero, it
        // means the client should decide its own window dimension..."
        //
        // For bounds hint: "If width and height are 0, it means bounds
        // is unknown..."
        fn new_dimensions(width: i32, height: i32) -> Result<Option<Dimensions>, ToplevelStateError> {
            if width == 0 && height == 0 {
                return Ok(None);
            }

            Dimensions::new_checked(width, height)
                .ok_or(ToplevelStateError::IntegerOverflow(width, height))
                .map(Some)
        }

        fn extract_serial(event: XdgSurfaceEvent) -> ToplevelConfigSerial {
            match event {
                XdgSurfaceEvent::Configure(cosplay_protocols_xdg_shell::xdg_surface::Configure { serial }) => ToplevelConfigSerial(serial),
            }
        }
    }
}

fn parse_enum_array<T: Eq + Hash + Enumeration<u32>>(bytes: Vec<u8>) -> HashSet<T> {
    let mut set = HashSet::new();

    let (chunks, _remainder) = bytes.as_chunks();

    for chunk in chunks {
        let repr = u32::from_ne_bytes(*chunk);
        set.insert(T::from_repr(repr));
    }

    set
}

#[cfg(test)]
mod tests {
    use cosplay_client_core::TestDriver;
    use cosplay_protocols_wayland::wl_surface;
    use cosplay_protocols_xdg_shell::{
        xdg_surface::GetToplevel,
        xdg_toplevel::{State, WmCapability},
    };

    use super::*;

    #[test]
    fn drop_toplevel_then_surface() {
        let mut driver = TestDriver::new();

        let compositor = driver.bind_global::<CompositorHandle>();

        let wayland_surface = compositor.create_surface().unwrap();
        driver.request_queue_rx.try_recv().unwrap();

        let xdg_surface = driver.bind_raw::<XdgSurface>();
        let toplevel = xdg_surface.request().init_subobject(|id| GetToplevel { id }).unwrap();
        driver.request_queue_rx.try_recv().unwrap();

        let wayland_surface_id = wayland_surface.id();
        let xdg_surface_id = xdg_surface.id();
        let toplevel_id = toplevel.id();

        let toplevel_handle = ToplevelHandle {
            wayland_surface,
            toplevel: toplevel.into(),
            xdg_surface: xdg_surface.into(),
        };

        drop(toplevel_handle);

        driver.assert_outbound_request::<xdg_toplevel::Destroy>(toplevel_id);
        driver.assert_outbound_request::<xdg_surface::Destroy>(xdg_surface_id);
        driver.assert_outbound_request::<wl_surface::Destroy>(wayland_surface_id);
    }

    #[test]
    fn parse_states() {
        assert_parse_array(&[State::Maximized, State::Resizing, State::TiledBottom]);
    }

    #[test]
    fn parse_capabilities() {
        assert_parse_array(&[WmCapability::Maximize, WmCapability::WindowMenu, WmCapability::Fullscreen]);
    }

    fn assert_parse_array<T: std::fmt::Debug + Clone + Copy + Eq + Hash + Enumeration<u32>>(items: &[T]) {
        let mut buffer = Vec::new();

        for item in items {
            let bytes = Enumeration::<u32>::to_repr(item).to_ne_bytes();
            buffer.extend_from_slice(&bytes);
        }

        let actual = parse_enum_array(buffer);

        let expected = HashSet::from_iter(items.iter().copied());

        assert_eq!(expected, actual);
    }
}
