use cosplay_agent::geometry::Rectangle;
use cosplay_client_core::*;
use cosplay_codec::ObjectId;
use cosplay_protocols_wayland::wl_surface::{self, WlSurface};

use crate::*;

/// Type-state marker for [`SurfaceHandle`].
pub struct Empty {
    _priv: (),
}

/// Type-state marker for [`SurfaceHandle`].
pub struct Pending<M> {
    /// Important to store a handle which is equal to or exceeds the lifetime of
    /// the buffer in order to avoid a destroy request on drop.
    ///
    /// "If a pending wl_buffer has been destroyed, the result is not
    /// specified... Clients seeking to maximise compatibility should not
    /// destroy pending buffers..."
    buffer: Option<Buffer<Available, M>>,
}

/// Handle to a `wl_surface` instance.
///
/// It is up the the creator of this surface to ensure that its roles do not change.
///
/// Drop implementation queues a [`wl_surface::Destroy`] request.
pub struct SurfaceHandle<S> {
    state: S,
    inner: ScopedObjectHandle<WlSurface>,
}

impl<S> SurfaceHandle<S> {
    /// Get the surface object's ID.
    pub fn id(&self) -> ObjectId<WlSurface> {
        self.inner.id()
    }

    /// Create a `CallbackHandle` awaitable.
    ///
    /// See [`wl_surface::Frame`] for more.
    pub fn callback_frame(&self) -> Result<CallbackHandle, RequestError> {
        self.inner.request().init_callback(|id| wl_surface::Frame { callback: id })
    }
}

impl SurfaceHandle<Empty> {
    pub(crate) fn empty(handle: ObjectHandle<WlSurface>) -> Self {
        Self { state: Empty { _priv: () }, inner: handle.into() }
    }

    /// Attach an available buffer to a surface and put it in a pending commit state.
    // FIXME: Return buffer if operation failed?
    pub fn attach<M>(self, buffer: Option<Buffer<Available, M>>) -> Result<SurfaceHandle<Pending<M>>, RequestError> {
        self.inner.request().enqueue(wl_surface::Attach {
            buffer: buffer.as_ref().map(Buffer::id),
            // See official `wl_surface::attach` for why x and y should be set
            // to zero. (Deprecated in favor of wl_surface::offset.)
            x: 0,
            y: 0,
        })?;

        Ok(SurfaceHandle { state: Pending { buffer }, inner: self.inner })
    }

    /// Committing an empty surface.
    ///
    /// Mostly used as way to trigger a surface initialization procedure (say for an `xdg_surface`).
    ///
    /// See [`SurfaceHandle::<Pending>::commit`] for the more common commit use-case.
    pub fn commit(&self) -> Result<(), RequestError> {
        self.inner.request().enqueue(wl_surface::Commit)
    }
}

impl<M> SurfaceHandle<Pending<M>> {
    /// Commit the surface and put it back in an empty state.
    ///
    /// No buffer is returned if no buffer was provided to [SurfaceHandle::attach].
    // FIXME: Return buffer if operation failed?
    #[expect(clippy::type_complexity)]
    pub fn commit(self) -> Result<(SurfaceHandle<Empty>, Option<Buffer<Committed, M>>), RequestError> {
        self.inner.request().enqueue(wl_surface::Commit)?;

        let this = SurfaceHandle { state: Empty { _priv: () }, inner: self.inner };

        let buffer = self.state.buffer.map(Buffer::committed);

        Ok((this, buffer))
    }

    /// Send a [`wl_surface::DamageBuffer`] request.
    pub fn damage_buffer(&self, rectangle: Rectangle) -> Result<(), RequestError> {
        // FIXME: What happens if coordinates are out of bounds?
        let Rectangle { x, y, width, height } = rectangle;

        self.inner
            .request()
            .enqueue(wl_surface::DamageBuffer { x, y, width: width as i32, height: height as i32 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_sends_destroy() {
        let mut driver = TestDriver::new();
        let surface_handle = SurfaceHandle::empty(driver.bind_raw());

        driver.assert_queued_destructor_on_drop::<cosplay_protocols_wayland::wl_surface::Destroy, _>(surface_handle.id(), surface_handle);
    }
}
