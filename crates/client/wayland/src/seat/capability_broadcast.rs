use std::marker::PhantomData;

use tokio::sync::broadcast::error::TryRecvError;

const BROADCAST_CAPACITY: usize = 1;

type RemovedCapabilityTx<T> = tokio::sync::broadcast::Sender<PhantomData<T>>;
type RemovedCapabilityRx<T> = tokio::sync::broadcast::Receiver<PhantomData<T>>;

pub struct CapabilityRemovedRx<T> {
    rx: RemovedCapabilityRx<T>,
    active: bool,
}

// WORKAROUND: avoid Debug bounds on I which comes with std derive.
impl<I> std::fmt::Debug for CapabilityRemovedRx<I> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CapabilityRemovedRx")
            .field("rx", &self.rx)
            .field("active", &self.active)
            .finish()
    }
}

impl<T> CapabilityRemovedRx<T> {
    pub fn is_active(&mut self) -> bool {
        if !self.active {
            // Short-circuit. Only one event is ever sent.
            return false;
        }

        match self.rx.try_recv() {
            Ok(_) | Err(TryRecvError::Closed) => {
                self.active = false;
            }
            Err(TryRecvError::Lagged(_)) => unreachable!("More than one removed event was sent."),
            Err(TryRecvError::Empty) => {
                // Nothing new
            }
        }

        self.active
    }
}
/// Sends a close broadcast on drop.
pub struct CapabilityBroadcast<T> {
    tx: RemovedCapabilityTx<T>,
}

impl<T> CapabilityBroadcast<T> {
    pub fn new() -> Self {
        let (tx, _) = tokio::sync::broadcast::channel(BROADCAST_CAPACITY);
        Self { tx }
    }

    pub fn subscribe(&self) -> CapabilityRemovedRx<T> {
        CapabilityRemovedRx { rx: self.tx.subscribe(), active: true }
    }
}

impl<T> Drop for CapabilityBroadcast<T> {
    fn drop(&mut self) {
        let _ = self.tx.send(PhantomData);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_active() {
        let tx = CapabilityBroadcast::<()>::new();

        let mut rx = tx.subscribe();

        assert!(rx.is_active());

        // Can be repeated.
        assert!(rx.is_active());
    }

    #[test]
    fn capability_removed() {
        let tx = CapabilityBroadcast::<()>::new();

        let mut rx = tx.subscribe();

        drop(tx);

        assert!(!rx.is_active());

        // Inactive state not dependent on new broadcast events.
        assert!(!rx.is_active());
    }
}
