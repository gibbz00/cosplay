use std::marker::PhantomData;

use cosplay_agent::geometry::Dimensions;
use cosplay_client_core::{ObjectEventsError, ObjectHandle, ScopedObjectHandle};
use cosplay_codec::ObjectId;
use cosplay_protocols_wayland::wl_buffer::{self, WlBuffer};

use crate::*;

/// Type state marker for [`Buffer`].
pub struct Committed {
    _priv: (),
}

/// Type state marker for [`Buffer`].
pub struct Available {
    _priv: (),
}

/// Type-safe wrapper for reading and writing to shared memory buffers.
pub struct Buffer<S, M> {
    state_marker: PhantomData<S>,

    // NB: Order matters, buffer destroyed before any objects held in M
    buffer_handle: ScopedObjectHandle<WlBuffer>,

    memory: M,
}

// WORKAROUND: avoid Debug bounds on S which comes with std derive.
impl<S, M: std::fmt::Debug> std::fmt::Debug for Buffer<S, M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShmBuffer")
            .field("state_marker", &self.state_marker)
            .field("buffer_handle", &self.buffer_handle)
            .field("memory", &self.memory)
            .finish()
    }
}

impl<S, M> Buffer<S, M> {
    pub(crate) fn id(&self) -> ObjectId<WlBuffer> {
        self.buffer_handle.id()
    }
}

impl<M> Buffer<Available, M> {
    /// # Safety
    ///
    /// Buffer has not yet been not committed to the server.
    pub unsafe fn from_parts(buffer_handle: ObjectHandle<WlBuffer>, memory: M) -> Self {
        Self { state_marker: PhantomData, buffer_handle: buffer_handle.into(), memory }
    }

    /// Expected to only be called in [`SurfaceHandle::<Pending>::commit`].
    pub(crate) fn committed(self) -> Buffer<Committed, M> {
        let Self { buffer_handle, memory, .. } = self;
        Buffer { state_marker: PhantomData, buffer_handle, memory }
    }
}

/// Mutable access to the shared memory region.
///
/// # Safety
///
/// Server should only read from buffer if the buffer is committed. This
/// invariant is ensured by returning said buffer as `Buffer<Committed>` from
/// `SurfaceHandle::commit`. Conversely, `Buffer<Available>` represents a state
/// in which the client can expect exclusive read write to the underlying memory
/// region.
impl<M> Buffer<Available, M> {
    /// Returns a reference to the backing memory of the buffer.
    pub fn memory(&self) -> &M {
        &self.memory
    }

    /// Returns a mutable reference to the backing memory of the buffer.
    pub fn memory_mut(&mut self) -> &mut M {
        &mut self.memory
    }
}

impl<M: BufferResize> Buffer<Available, M> {
    /// Takes ownership of self to prevent the buffer from being reused in a semi-broken state
    /// in case of an resize error.
    //
    // IMPROVEMENT: Support changing pixel format on resize?
    //
    // For wl_shm: Would require re-check of supported formats from via wl_shm.
    pub fn resize(mut self, dimensions: Dimensions) -> Result<Self, BufferResizeError> {
        let current = self.memory.current_size();
        // XXX: If pixel formats are allowed to change, then checking
        // dimensions only is not enough.
        if current.dimensions == dimensions {
            return Ok(self);
        }

        let new_size = BufferSizeParameters::new(dimensions, current.format)?;

        // NB: Do not continue if destroy fails. Unscope therefore
        // the object to send a singular *fallible* destroy request.
        self.buffer_handle
            .unscope()
            .request()
            .enqueue(wl_buffer::Destroy)
            .map_err(BufferResizeError::DestroyRequest)?;

        let new_buffer = self
            .memory
            .resize(new_size)
            .map_err(|err| BufferResizeError::MemoryResize(err.into()))?;

        Ok(Self {
            state_marker: PhantomData,
            buffer_handle: new_buffer.into(),
            memory: self.memory,
        })
    }
}

impl<M> Buffer<Committed, M> {
    /// Wait for a committed buffer to be released by the server, for it to then
    /// be available for making reads and writes to.
    // FIXME: Return commit buffer back if event error?
    pub async fn release(mut self) -> Result<Buffer<Available, M>, ObjectEventsError> {
        // wl_buffer interface is frozen to one event, no need to match on them.
        self.buffer_handle.event().recv().await?;

        let Self { buffer_handle, memory, .. } = self;
        Ok(Buffer { state_marker: PhantomData, buffer_handle, memory })
    }
}
