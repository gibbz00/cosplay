use cosplay_codec::{EncodeMessage, Message, ObjectId};
use cosplay_core_client::*;
use cosplay_protocols_wayland::{
    wl_pointer::{WlPointer, WlPointerEvent},
    wl_seat::{self, WlSeat},
};

use crate::*;

/// Handle to a `wl_pointer` returned from [`SeatHandle::get_pointer`].
#[derive(Debug)]
pub struct PointerHandle {
    inner: ScopedObjectHandle<WlPointer>,
    capability: CapabilityRemovedRx<Pointer>,
}

impl DeviceHandle for PointerHandle {
    type Device = Pointer;
    type Inner = WlPointer;

    fn new(handle: ObjectHandle<Self::Inner>, capability_removed_rx: CapabilityRemovedRx<Pointer>) -> Self {
        Self { inner: handle.into(), capability: capability_removed_rx }
    }

    fn request(new_id: ObjectId<Self::Inner>) -> impl Message<Interface = WlSeat> + EncodeMessage {
        wl_seat::GetPointer { id: new_id }
    }
}

/// Error returned from [`PointerHandle::next_event`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum PointerEventError {
    #[error("Pointer capability removed event received. Further pointer actions will all error.")]
    CapabilityRemoved,
    #[error("Failed to process inbound event: {0}")]
    Events(#[from] ObjectEventsError),
}

impl PointerHandle {
    /// Wait for the next [`WlPointerEvent`].
    // TODO: Somewhat temporary. May happen to be removed once proper event framing is implemented.
    pub async fn next_event(&mut self) -> Result<WlPointerEvent, PointerEventError> {
        if !self.capability.is_active() {
            return Err(PointerEventError::CapabilityRemoved);
        }

        self.inner.event().recv().await.map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_sends_release() {
        let capability_broadcast = CapabilityBroadcast::new();

        let mut driver = TestDriver::new();

        let pointer_handle = PointerHandle::new(driver.bind_raw(), capability_broadcast.subscribe());

        driver.assert_queued_destructor_on_drop::<cosplay_protocols_wayland::wl_pointer::Release, _>(
            pointer_handle.inner.id(),
            pointer_handle,
        );
    }
}
