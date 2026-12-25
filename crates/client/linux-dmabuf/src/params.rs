// TEMP:
#![allow(missing_docs)]

use std::{marker::PhantomData, os::fd::OwnedFd, sync::Arc};

use cosplay_client_core::{ObjectEventsError, ObjectHandle, RequestError, ScopedObjectHandle};
use cosplay_client_wayland::buffer::{Available, Buffer};
use cosplay_codec::Interface;
use cosplay_protocols_linux_dmabuf::zwp_linux_buffer_params_v1::{self, ZwpLinuxBufferParamsV1, ZwpLinuxBufferParamsV1Event};
use cosplay_protocols_wayland::wl_buffer::WlBuffer;

/// (Code, Message)
type BufferedErrors = Vec<(u32, String)>;

pub struct Pending;

pub struct Ready;

// TODO: document builder pattern (and maybe provide example)
pub struct LinuxDmaBufParams<S> {
    state_marker: PhantomData<S>,
    handle: ScopedObjectHandle<ZwpLinuxBufferParamsV1>,
    plane_idx: u32,
    // Only to provide cancel safety to `Self::finish`.
    buffered_errors: BufferedErrors,
}

// TODO: Part of tranche selection:
// 1) Ask feedback from KMS via wayland and support from Vulkan.
// 2) Intersection forwarded to device allocator, which selects the ones it thinks it most
//    appropriate.
// 3) Returned values registered to params object, which is then sent to the server.
pub struct AddParams {
    // TODO: Placing it behind an Arc is likely not the dumbest of ideas
    // since different planes may point to the same buffer, but with different
    // offsets. Or is a fdup call required?
    pub fd: Arc<OwnedFd>,
    pub offset: u32,
    pub stride: u32,
    pub modifier: u64,
}

impl LinuxDmaBufParams<Pending> {
    pub(crate) fn new(handle: ObjectHandle<ZwpLinuxBufferParamsV1>) -> Self {
        Self {
            state_marker: PhantomData,
            handle: handle.into(),
            plane_idx: 0,
            buffered_errors: Vec::new(),
        }
    }
}

impl<S> LinuxDmaBufParams<S> {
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
            buffered_errors: self.buffered_errors,
        })
    }
}

// TODO: how are these provided?
pub struct CreateParams {
    pub width: u32,
    pub height: u32,
    pub format: u32,
    pub flags: zwp_linux_buffer_params_v1::Flags,
}

#[derive(Debug, thiserror::Error)]
pub enum CreateError {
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
    // TODO: document why create_immed isn't exposed
    // TODO: document cancel safety of returned errors
    // TODO: Document why self is consumed to prevent create from being called multiple times.
    // TODO: return a wrapped wl_buffer?
    pub async fn finish(mut self, params: CreateParams) -> Result<Buffer<Available, LinuxDrmBuffer>, CreateError> {
        let CreateParams { width, height, format, flags } = params;

        self.handle.request().enqueue(zwp_linux_buffer_params_v1::Create {
            // If u32 overflows the server will return INVALID_DIMENSIONS anyways.
            width: width.cast_signed(),
            height: height.cast_signed(),
            format,
            flags: flags.into(),
        })?;

        loop {
            match self.handle.event().recv().await {
                Ok(ok_event) => match ok_event {
                    ZwpLinuxBufferParamsV1Event::Created(created) => {
                        return self
                            .handle
                            .request()
                            // `WlBuffer` frozen to version 1.
                            .register_object(created.buffer, WlBuffer::VERSION)
                            .map(|raw_buffer|
                                // SAFETY: Buffer has not been committed to the server.
                                unsafe { Buffer::from_parts(raw_buffer, LinuxDrmBuffer { _priv: () }) })
                            // Technically not a request error. Just don't
                            // see the need to create another enum variant.
                            .ok_or(RequestError::MediatorDown.into());
                    }
                    ZwpLinuxBufferParamsV1Event::Failed(_) => {
                        // Failed comes after all the errors caused by the "add"
                        // requests, and presumably after any errors caused by
                        // the "create" request. No more listening required in
                        // other words.
                        break;
                    }
                },
                Err(ObjectEventsError::ErrorEvent { code, message }) => {
                    self.buffered_errors.push((code, message));
                }
                Err(err) => return Err(err.into()),
            }
        }

        // IMPROVEMENT: decode errors to some decree? Many should be unreachable
        // given the encapsulation within `Self`.
        Err(CreateError::Failed(self.buffered_errors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increment_plane_idx() {
        todo!()
    }

    #[test]
    fn buffered_errors_are_cancel_safe() {
        // Cancel of finish does not cause received errors to be dropped.
        todo!()
    }
}
