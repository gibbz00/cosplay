//! Items for managing compositor surfaces and regions.

mod handle;
pub use handle::CompositorHandle;

mod region;
pub use region::RegionHandle;

mod surface;
pub use surface::{Empty, Pending, SurfaceHandle};
