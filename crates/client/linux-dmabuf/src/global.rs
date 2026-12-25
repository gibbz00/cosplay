use cosplay_client_core::{GlobalHandle, ObjectHandle, RequestError, ScopedObjectHandle};
use cosplay_client_wayland::compositor::{Empty, SurfaceHandle};
use cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_v1::{self, ZwpLinuxDmabufV1};

use crate::*;

/// Global entry-point for working with the Linux DMABUF extension.
///
/// Created with  [RegistryHandle::bind].
///
/// [RegistryHandle::bind]: cosplay_client_core::RegistryHandle::bind
pub struct LinuxDmaBuf {
    handle: ScopedObjectHandle<ZwpLinuxDmabufV1>,
}

impl GlobalHandle for LinuxDmaBuf {
    type Interface = ZwpLinuxDmabufV1;

    fn from_raw(handle: ObjectHandle<Self::Interface>) -> Self {
        Self { handle: handle.into() }
    }
}

impl LinuxDmaBuf {
    /// Wrapper for [`zwp_linux_dmabuf_v1::GetSurfaceFeedback`].
    ///
    /// Get DMA-BUF requirements for a given surface such that the compositor
    /// can import its contents.
    pub fn get_surface_feedback(&self, surface: &SurfaceHandle<Empty>) -> Result<LinuxDmaBufFeedback, RequestError> {
        self.handle
            .request()
            .init_subobject(|feedback_id| zwp_linux_dmabuf_v1::GetSurfaceFeedback { id: feedback_id, surface: surface.id() })
            .map(LinuxDmaBufFeedback::new)
    }

    /// Wrapper for [`zwp_linux_dmabuf_v1::GetDefaultFeedback`].
    ///
    /// For when the compositor does not support per surface feedback.
    /// ([`Self::get_surface_feedback`])
    pub fn get_default_feedback(&self) -> Result<LinuxDmaBufFeedback, RequestError> {
        self.handle
            .request()
            .init_subobject(|feedback_id| zwp_linux_dmabuf_v1::GetDefaultFeedback { id: feedback_id })
            .map(LinuxDmaBufFeedback::new)
    }

    /// Wrapper for [`zwp_linux_dmabuf_v1::CreateParams`].
    ///
    /// See [`LinuxDmaBufParams`] for more info.
    pub fn create_params(&self) -> Result<LinuxDmaBufParams<Pending>, RequestError> {
        self.handle
            .request()
            .init_subobject(|params_id| zwp_linux_dmabuf_v1::CreateParams { params_id })
            .map(LinuxDmaBufParams::new)
    }
}
