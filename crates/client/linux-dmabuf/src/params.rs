use std::{marker::PhantomData, os::fd::OwnedFd, sync::Arc};

use cosplay_client_core::{ObjectEventsError, ObjectHandle, RequestError, ScopedObjectHandle};
use cosplay_client_wayland::buffer::{Available, Buffer};
use cosplay_codec::Interface;
use cosplay_protocols_linux_dmabuf::zwp_linux_buffer_params_v1::{self, ZwpLinuxBufferParamsV1, ZwpLinuxBufferParamsV1Event};
use cosplay_protocols_wayland::wl_buffer::WlBuffer;

/// (Code, Message)
type BufferedErrors = Vec<(u32, String)>;

/// Type state marker for [`LinuxDmaBufParams`].
pub struct Pending;

/// Type state marker for [`LinuxDmaBufParams`].
pub struct Ready;

/// Created with [`LinuxDmaBuf::create_params`](crate::LinuxDmaBuf::create_params).
///
/// Uses a type state and builder-like API pattern for forcing at least call to [`Self::add_plane`]
/// before it is possible to call [`Self::create_buffer`].
pub struct LinuxDmaBufParams<S> {
    state_marker: PhantomData<S>,
    handle: ScopedObjectHandle<ZwpLinuxBufferParamsV1>,
    plane_idx: u32,
}

/// Passed to [`LinuxDmaBufParams::add_plane`].
///
/// Also see [`zwp_linux_buffer_params_v1::Add`] for further field descriptions.
#[allow(missing_docs)]
pub struct AddParams {
    // TODO: Placing it behind an Arc is likely not the dumbest of ideas
    // since different planes may point to the same buffer, but with different
    // offsets. Or is a fdup call required regardless?
    pub fd: Arc<OwnedFd>,
    pub offset: u32,
    pub stride: u32,
    pub modifier: u64,
}

impl LinuxDmaBufParams<Pending> {
    pub(crate) fn new(handle: ObjectHandle<ZwpLinuxBufferParamsV1>) -> Self {
        Self { state_marker: PhantomData, handle: handle.into(), plane_idx: 0 }
    }
}

impl<S> LinuxDmaBufParams<S> {
    /// Forward a [`zwp_linux_buffer_params_v1::Add`].
    ///
    /// Bumps the internal `plane_idx` counter for the next call to `add_plane()`.
    pub fn add_plane(self, params: AddParams) -> Result<LinuxDmaBufParams<Ready>, RequestError> {
        let AddParams { fd, offset, stride, modifier } = params;

        let modifier_hi = (modifier >> 32) as u32;
        let modifier_lo = (modifier & 0xFFFF_FFFF) as u32;

        self.handle.request().enqueue(zwp_linux_buffer_params_v1::Add {
            fd,
            plane_idx: self.plane_idx,
            offset,
            stride,
            modifier_hi,
            modifier_lo,
        })?;

        Ok(LinuxDmaBufParams {
            state_marker: PhantomData,
            handle: self.handle,
            plane_idx: self.plane_idx + 1,
        })
    }
}

/// Passed [`LinuxDmaBufParams::create_buffer`].
///
/// Also see [`zwp_linux_buffer_params_v1::Create`] for further field descriptions.
#[allow(missing_docs)]
pub struct CreateParams {
    pub width: u32,
    pub height: u32,
    /// drm_fourcc format code..
    pub format: u32,
    pub flags: zwp_linux_buffer_params_v1::Flags,
}

/// Error returned from [`LinuxDmaBufParams::create_buffer`].
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum CreateBufferError {
    #[error("Failed to send request.")]
    Request(#[from] RequestError),
    #[error("Failed to receive create response.")]
    Event(#[from] ObjectEventsError),
    #[error("Create response retuned failure.")]
    Failed(BufferedErrors),
}

pub struct LinuxDrmBuffer {
    _priv: (),
}

impl LinuxDmaBufParams<Ready> {
    /// Sent a final [`zwp_linux_buffer_params_v1::Create`] and waiting for the result.
    ///
    /// Consumes self to avoid the params object from being re-used, as expected
    /// by the protocol specification.
    ///
    /// `zwp_linux_buffer_params_v1::create_immed` is not exposed as an option due to its
    /// [contrived]—arguably [poor]—error-handling. (Fail in two step and leave the the resulting
    /// state to be compositor implementation-defined.)
    ///
    /// [contrived]: https://gitlab.freedesktop.org/wayland/wayland-protocols/-/work_items/71#note_1331432
    /// [poor]: https://gitlab.freedesktop.org/wayland/wayland-protocols/-/work_items/308#note_3338415
    pub async fn create_buffer(mut self, params: CreateParams) -> Result<Buffer<Available, LinuxDrmBuffer>, CreateBufferError> {
        let CreateParams { width, height, format, flags } = params;

        self.handle.request().enqueue(zwp_linux_buffer_params_v1::Create {
            // If u32 overflows the server will return INVALID_DIMENSIONS anyways.
            width: width.cast_signed(),
            height: height.cast_signed(),
            format,
            flags: flags.into(),
        })?;

        let mut buffered_errors = Vec::new();

        loop {
            match self.handle.event().recv().await {
                Ok(ZwpLinuxBufferParamsV1Event::Created(created)) => {
                    return self
                        .handle
                        .request()
                        .register_object(
                            created.buffer,
                            // `WlBuffer` frozen to version 1.
                            WlBuffer::VERSION,
                        )
                        .map(|raw_buffer|
                                // SAFETY: Buffer has not been committed to the server.
                                unsafe { Buffer::from_parts(raw_buffer, LinuxDrmBuffer { _priv: () }) })
                        // Technically not a request error. Just don't
                        // see the need to create another enum variant.
                        .ok_or(RequestError::MediatorDown.into());
                }
                Ok(ZwpLinuxBufferParamsV1Event::Failed(_)) => {
                    // Failed comes after all the errors caused by the "add"
                    // requests, and presumably after any errors caused by
                    // the "create" request. No more listening required in
                    // other words.
                    //
                    // IMPROVEMENT: decode errors to some decree?
                    // Many should be unreachable given the
                    // encapsulation within `Self`.
                    return Err(CreateBufferError::Failed(buffered_errors));
                }
                Err(ObjectEventsError::ErrorEvent { code, message }) => {
                    buffered_errors.push((code, message));
                }
                Err(err) => return Err(err.into()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::fd::FromRawFd;

    use cosplay_client_core::TestDriver;

    use super::*;

    #[test]
    fn increment_plane_idx() {
        let mut driver = TestDriver::new();

        let raw = driver.bind_raw::<ZwpLinuxBufferParamsV1>();
        let params_handle = LinuxDmaBufParams::new(raw);

        assert_eq!(0, params_handle.plane_idx);

        let mock_fd = Arc::new(unsafe { OwnedFd::from_raw_fd(0) });

        let params_handle = params_handle
            .add_plane(AddParams { fd: mock_fd.clone(), offset: 0, stride: 0, modifier: 0 })
            .unwrap();
        let add_event = driver.assert_outbound_request::<zwp_linux_buffer_params_v1::Add>(params_handle.handle.id());
        assert_eq!(0, add_event.plane_idx);

        assert_eq!(1, params_handle.plane_idx);

        let params_handle = params_handle
            .add_plane(AddParams { fd: mock_fd.clone(), offset: 0, stride: 0, modifier: 0 })
            .unwrap();
        let add_event = driver.assert_outbound_request::<zwp_linux_buffer_params_v1::Add>(params_handle.handle.id());
        assert_eq!(1, add_event.plane_idx);

        std::mem::forget(mock_fd);
    }
}
