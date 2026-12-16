use cosplay_client_core::*;
use cosplay_codec::{EncodeMessage, Message, ObjectId};
use cosplay_protocols_wayland::{
    wl_seat::{self, WlSeat},
    wl_touch::{WlTouch, WlTouchEvent},
};

use crate::*;

/// Handle to a `wl_touch` returned from [`SeatHandle::get_touch`].
#[derive(Debug)]
pub struct TouchHandle {
    inner: ScopedObjectHandle<WlTouch>,
    capability: CapabilityRemovedRx<Touch>,
}

impl DeviceHandle for TouchHandle {
    type Device = Touch;
    type Inner = WlTouch;

    fn new(handle: ObjectHandle<Self::Inner>, capability_removed_rx: CapabilityRemovedRx<Touch>) -> Self {
        Self { inner: handle.into(), capability: capability_removed_rx }
    }

    fn request(new_id: ObjectId<Self::Inner>) -> impl Message<Interface = WlSeat> + EncodeMessage {
        wl_seat::GetTouch { id: new_id }
    }
}

/// Error returned from [`TouchHandle::next_event`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum TouchEventError {
    #[error("Touch capability removed event received. Further touch actions will all error.")]
    CapabilityRemoved,
    #[error("Failed to process inbound event: {0}")]
    Events(#[from] ObjectEventsError),
}

impl TouchHandle {
    /// Wait for the next [`WlTouchEvent`].
    // TODO: Somewhat temporary. May happen to be removed once proper event framing is implemented.
    pub async fn next_event(&mut self) -> Result<WlTouchEvent, TouchEventError> {
        if !self.capability.is_active() {
            return Err(TouchEventError::CapabilityRemoved);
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

        let handle = TouchHandle::new(driver.bind_raw(), capability_broadcast.subscribe());

        driver.assert_queued_destructor_on_drop::<cosplay_protocols_wayland::wl_touch::Release, _>(handle.inner.id(), handle);
    }
}
