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

/// Stream for receiving, decoding, and desiralizing wayland messages.
pub struct WaylandMessageStream<R> {
    frame_reader: FramedRead<R, OpaqueFrameDecoder>,
}

impl<R> WaylandMessageStream<R> {
    /// Create a new message stream from an underlying I/O stream.
    pub fn new(stream: R) -> Self {
        Self { frame_reader: FramedRead::new(stream, OpaqueFrameDecoder::default()) }
    }

    /// Consume self and return the underlying I/O stream.
    pub fn into_inner(self) -> R {
        self.frame_reader.into_inner()
    }
}

impl<R: AsyncRead + AncillaryReadBuffer + Unpin> WaylandMessageStream<R> {
    /// Receive an opaque wayland message.
    ///
    /// Most users will then want to call [`OpaqueMessage::matches`] and
    /// [`OpaqueMessage::into_concrete`].
    pub async fn receive_opaque(&mut self) -> Option<Result<OpaqueMessage, OpaqueFrameDecodeError>> {
        self.frame_reader.next().await.map(|result| {
            let frame = result?;

            let OpaqueFrame { object_id, op_code, argument_buffer } = frame;

            // Drain entire file descriptor buffer to ensure they
            // aren't mistaken for belonging to the next frame.
            let fd_buffer = self.frame_reader.get_mut().get_descriptors().into_iter().map(Arc::new).collect();

            let object_id = OpaqueObjectId(object_id);
            let message = OpaqueMessage { object_id, op_code, argument_buffer, fd_buffer };

            Ok(message)
        })
    }
}
