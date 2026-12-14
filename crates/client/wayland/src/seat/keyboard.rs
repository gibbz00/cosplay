use cosplay_codec::{EncodeMessage, Message, ObjectId};
use cosplay_core_client::*;
use cosplay_protocols_wayland::{
    wl_keyboard::{WlKeyboard, WlKeyboardEvent},
    wl_seat::{self, WlSeat},
};

use crate::*;

/// Handle to a `wl_keyboard` returned from [`SeatHandle::get_keyboard`].
#[derive(Debug)]
pub struct KeyboardHandle {
    inner: ScopedObjectHandle<WlKeyboard>,
    capability: CapabilityRemovedRx<Keyboard>,
}

impl DeviceHandle for KeyboardHandle {
    type Device = Keyboard;
    type Inner = WlKeyboard;

    fn new(handle: ObjectHandle<Self::Inner>, capability_removed_rx: CapabilityRemovedRx<Keyboard>) -> Self {
        Self { inner: handle.into(), capability: capability_removed_rx }
    }

    fn request(new_id: ObjectId<Self::Inner>) -> impl Message<Interface = WlSeat> + EncodeMessage {
        wl_seat::GetKeyboard { id: new_id }
    }
}

/// Error returned from [`KeyboardHandle::next_event`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum KeyboardEventError {
    #[error("Keyboard capability removed event received. Further keyboard actions will all error.")]
    CapabilityRemoved,
    #[error("Failed to process inbound event: {0}")]
    Events(#[from] ObjectEventsError),
}

impl KeyboardHandle {
    /// Wait for the next [`WlKeyboardEvent`].
    // TODO: Somewhat temporary. May happen to be removed once proper event framing is implemented.
    pub async fn next_event(&mut self) -> Result<WlKeyboardEvent, KeyboardEventError> {
        if !self.capability.is_active() {
            return Err(KeyboardEventError::CapabilityRemoved);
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
        let keyboard_handle = KeyboardHandle::new(driver.bind_raw(), capability_broadcast.subscribe());

        driver.assert_queued_destructor_on_drop::<cosplay_protocols_wayland::wl_keyboard::Release, _>(
            keyboard_handle.inner.id(),
            keyboard_handle,
        );
    }
}
