//! Items for managing user input related objects.

mod device_type;
pub(crate) use device_type::{DeviceHandle, Keyboard, Pointer, Touch};

mod capability_broadcast;
pub(crate) use capability_broadcast::{CapabilityBroadcast, CapabilityRemovedRx};

mod handle;
pub use handle::{SeatGetInputError, SeatHandle};

mod pointer;
pub use pointer::{PointerEventError, PointerHandle};

mod keyboard;
pub use keyboard::{KeyboardEventError, KeyboardHandle};

mod touch;
pub use touch::{TouchEventError, TouchHandle};
