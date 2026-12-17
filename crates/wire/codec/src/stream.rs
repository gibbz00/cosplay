// IMPROVEMENT: split out from codec crate? Adds a decent portion of
// dependencies not needed for generators and the like.

use std::sync::Arc;

use cosplay_ancillary::{AncillaryReadBuffer, AncillaryWriteBuffer};
use futures_util::{SinkExt, StreamExt};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_util::codec::{FramedRead, FramedWrite};

use crate::*;

/// Sans-IO ish stream for serializing, encoding and sending wayland messages.
pub struct WaylandMessageSink<W> {
    frame_writer: FramedWrite<W, OpaqueFrameEncoder>,
}

impl<W> WaylandMessageSink<W> {
    /// Create a new message sink from an underlying I/O sink.
    pub fn new(sink: W) -> Self {
        Self { frame_writer: FramedWrite::new(sink, OpaqueFrameEncoder::default()) }
    }

    /// Consume self and return the underlying I/O sink.
    pub fn into_inner(self) -> W {
        self.frame_writer.into_inner()
    }
}

impl<W: AsyncWrite + AncillaryWriteBuffer + Unpin> WaylandMessageSink<W> {
    /// Send (and flush) a concrete wayland message.
    pub async fn send_concrete<M: Message + EncodeMessage>(
        &mut self,
        object_id: ObjectId<M::Interface>,
        message: M,
    ) -> Result<(), OpaqueFrameEncodeError> {
        let opaque_message = OpaqueMessage::from_concrete(object_id, message);
        self.send_opaque(opaque_message).await
    }

    /// Send (and flush) an opaque wayland message.
    pub async fn send_opaque(&mut self, opaque_message: OpaqueMessage) -> Result<(), OpaqueFrameEncodeError> {
        let OpaqueMessage { object_id, op_code, argument_buffer, fd_buffer } = opaque_message;

        let frame = OpaqueFrame { object_id: object_id.0, op_code, argument_buffer };

        // Overwrite makes sure any previous file descriptors
        // aren't included the new message to send.
        self.frame_writer.get_mut().set_descriptors(fd_buffer);

        // Flushing (over just feed) guarantees that file descriptors
        // forwarded in previously fed messages, which would make them
        // be sent earlier than they should.
        self.frame_writer.send(&frame).await
    }
}

/// Stream for receiving, decoding, and deserializing wayland messages.
pub struct WaylandMessageStream<R, D> {
    fd_hint_map: FdHintMap<D>,
    frame_reader: FramedRead<R, OpaqueFrameDecoder>,
}

impl<R, D> WaylandMessageStream<R, D> {
    /// Create a new message stream from an underlying I/O stream.
    pub fn new(stream: R) -> Self {
        Self {
            fd_hint_map: FdHintMap::new(),
            frame_reader: FramedRead::new(stream, OpaqueFrameDecoder::default()),
        }
    }

    /// Consume self and return the underlying I/O stream.
    pub fn into_inner(self) -> R {
        self.frame_reader.into_inner()
    }
}

/// Error returned from [`WaylandMessageStream::receive_opaque`]
#[derive(Debug, thiserror::Error)]
#[allow(missing_docs)]
pub enum WaylandStreamError {
    #[error("Unknown fd argument count. Object may either not be registered, or have a resolver which does not recognize the op_code.")]
    UnknownFdCount,
    #[error("Not enough file descriptors present in read buffer for the given message.")]
    MissingFds,
    #[error("Failed to decode opaque message.")]
    DecodeError(#[from] OpaqueFrameDecodeError),
}

impl<R: AsyncRead + AncillaryReadBuffer + Unpin, D> WaylandMessageStream<R, D> {
    /// Get access to the [`FdHintMap`], predominantly to register new objects.
    pub fn fd_hint_map(&mut self) -> &mut FdHintMap<D> {
        &mut self.fd_hint_map
    }

    /// Receive an opaque wayland message.
    ///
    /// Most users will then want to call [`OpaqueMessage::matches`] and
    /// [`OpaqueMessage::into_concrete`].
    ///
    /// # File descriptor errors
    ///
    /// Receive opaque will error if it receives a message with an unknown
    /// amount of expected fd arguments. Such errors should be considered fatal
    /// as, as the fd queue may now be out of sync.
    ///
    /// The `WaylandStream`'s [`FdHintMap`] *must* as such be updated
    /// for every new object known to the client or server by using
    /// `.fd_hint_map().register{,_opaque}()`.
    ///
    /// Servers should not be sending events for objects the client does not
    /// know of, and clients should not be sending requests to objects which
    /// servers have not advertised support for. Failed fd count lookups should
    /// in other words rarely occur provided each agent makes sure to properly
    /// register objects it knows about.
    pub async fn receive_opaque(&mut self) -> Option<Result<OpaqueMessage, WaylandStreamError>> {
        self.frame_reader.next().await.map(|result| {
            let frame = result?;

            let OpaqueFrame { object_id, op_code, argument_buffer } = frame;
            let object_id = OpaqueObjectId(object_id);

            let fd_arg_count = self
                .fd_hint_map
                .query(object_id, op_code)
                .ok_or(WaylandStreamError::UnknownFdCount)?;

            let fd_buffer = self
                .frame_reader
                .get_mut()
                .get_descriptors(fd_arg_count)
                .ok_or(WaylandStreamError::MissingFds)?
                .into_iter()
                .map(Arc::new)
                .collect();

            let message = OpaqueMessage { object_id, op_code, argument_buffer, fd_buffer };

            Ok(message)
        })
    }
}
