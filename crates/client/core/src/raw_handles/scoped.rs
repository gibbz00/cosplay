use std::ops::{Deref, DerefMut};

use cosplay_codec::{EncodeMessage, Message, ReleaseRequest};

use crate::*;

#[impl_tools::autoimpl(Debug)]
pub struct ScopedObjectHandle<I: ReleaseRequest>(Option<ObjectHandle<I>>)
where
    I::Message: Message<Interface = I> + EncodeMessage;

impl<I: ReleaseRequest> ScopedObjectHandle<I>
where
    I::Message: Message<Interface = I> + EncodeMessage,
{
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
