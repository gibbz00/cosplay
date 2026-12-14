use std::ops::{Deref, DerefMut};

use cosplay_codec::{EncodeMessage, Message, ReleaseRequest};

use crate::*;

/// Wraps a [`ObjectHandle`] with a drop implementation that sends the object's
/// destructor request on drop.
///
/// The [`ReleaseRequest`] trait implementation is automatically provided by `cosplay_generator`.
pub struct ScopedObjectHandle<I: ReleaseRequest>(Option<ObjectHandle<I>>)
where
    I::Message: Message<Interface = I> + EncodeMessage;

impl<I: ReleaseRequest> ScopedObjectHandle<I>
where
    I::Message: Message<Interface = I> + EncodeMessage,
{
    /// Take out the object handle from the scope wrapper, say to avoid calling the
    /// destructor request on drop.
    pub fn unscope(mut self) -> ObjectHandle<I> {
        std::mem::take(&mut self.0).expect("Handle was taken more than once.")
    }
}

impl<I: ReleaseRequest> Deref for ScopedObjectHandle<I>
where
    I::Message: Message<Interface = I> + EncodeMessage,
{
    type Target = ObjectHandle<I>;

    fn deref(&self) -> &Self::Target {
        self.0.as_ref().expect("Handle was dropped.")
    }
}

impl<I: ReleaseRequest> DerefMut for ScopedObjectHandle<I>
where
    I::Message: Message<Interface = I> + EncodeMessage,
{
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0.as_mut().expect("Handle was dropped.")
    }
}

impl<I: ReleaseRequest> From<ObjectHandle<I>> for ScopedObjectHandle<I>
where
    I::Message: Message<Interface = I> + EncodeMessage,
{
    fn from(value: ObjectHandle<I>) -> Self {
        Self(Some(value))
    }
}

impl<I: ReleaseRequest> Drop for ScopedObjectHandle<I>
where
    I::Message: Message<Interface = I> + EncodeMessage,
{
    fn drop(&mut self) {
        if let Some(inner) = &mut self.0 {
            let _ = inner.request().enqueue(I::message());
        }
    }
}

// WORKAROUND: avoid Debug bounds on I which comes with std derive.
impl<I: ReleaseRequest> std::fmt::Debug for ScopedObjectHandle<I>
where
    I::Message: Message<Interface = I> + EncodeMessage,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ScopedObjectHandle").field(&self.0).finish()
    }
}

#[cfg(test)]
mod tests {
    use cosplay_protocols_wayland::wl_shm::{Release, WlShm};

    use super::*;

    #[test]
    fn destructor_on_drop() {
        let mut driver = TestDriver::new();
        let raw = driver.bind_raw::<WlShm>();

        driver.assert_queued_destructor_on_drop::<Release, ScopedObjectHandle<WlShm>>(raw.id(), raw.into());
    }

    #[test]
    fn unscope_skips_drop() {
        let mut driver = TestDriver::new();
        let raw = driver.bind_raw::<WlShm>();

        ScopedObjectHandle::from(raw).unscope();

        assert!(driver.request_queue_rx.is_empty());
    }
}
