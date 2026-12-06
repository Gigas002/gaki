//! The traits generated messages implement, and the message-kind wrapper.

pub use protobuf;
use protobuf::Enum;
use std::fmt::Debug;
use std::io::{Read, Write};

/// A protobuf service: the marker named by its methods.
pub trait RpcService {
    /// The service's name, as Steam spells it.
    const SERVICE_NAME: &'static str;
}

/// A protobuf message for an rpc method with associated response
pub trait RpcMethod: protobuf::Message + RpcMessage {
    /// The method's name, as `Service.Method#1`.
    const METHOD_NAME: &'static str;
    /// The message the method answers with.
    type Response: RpcMessage;
}

/// A protobuf message send as either request or response
pub trait RpcMessage: Debug + Sized {
    /// Read a message from `_reader`.
    fn parse(_reader: &mut dyn Read) -> protobuf::Result<Self>;

    /// Write the message to `_writer`.
    fn write(&self, _writer: &mut dyn Write) -> protobuf::Result<()>;

    /// The message's encoded size in bytes.
    fn encode_size(&self) -> usize;
}

/// An empty message
impl RpcMessage for () {
    fn parse(_reader: &mut dyn Read) -> protobuf::Result<Self> {
        Ok(())
    }

    fn write(&self, _writer: &mut dyn Write) -> protobuf::Result<()> {
        Ok(())
    }

    fn encode_size(&self) -> usize {
        0
    }
}

/// An rpc message with associated kind.
///
/// The associated kind is used to differentiate incoming messages
pub trait RpcMessageWithKind: RpcMessage {
    /// The enum the kind is taken from.
    type KindEnum: MsgKindEnum;
    /// The message's kind.
    const KIND: Self::KindEnum;
}

/// A generic wrapper for "kind" constants used by network messages
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct MsgKind(pub i32);

impl MsgKind {
    /// The kind's number.
    pub fn value(&self) -> i32 {
        self.0
    }
}

impl From<MsgKind> for i32 {
    fn from(value: MsgKind) -> Self {
        value.0
    }
}

/// The bit a message's kind carries when its body is protobuf.
pub const PROTO_MASK: u32 = 0x80000000;

/// An enum containing "kind" constants used by the network messages
///
/// Though it is possible to use the generic [`MsgKind`] struct. Applications shipping their own protobufs
/// are encouraged to create their own enums containing the constants in use for ease of use.
pub trait MsgKindEnum: Enum + Debug {
    /// The kind's number.
    fn enum_value(&self) -> i32 {
        <Self as Enum>::value(self)
    }

    /// The kind as sent on the wire: with [`PROTO_MASK`] for a protobuf body.
    fn encode_kind(&self, is_protobuf: bool) -> u32 {
        if is_protobuf {
            self.enum_value() as u32 | PROTO_MASK
        } else {
            self.enum_value() as u32
        }
    }
}

impl<T: MsgKindEnum> From<T> for MsgKind {
    fn from(value: T) -> Self {
        MsgKind(value.enum_value())
    }
}

impl<T: MsgKindEnum> PartialEq<T> for MsgKind {
    fn eq(&self, other: &T) -> bool {
        self.0.eq(&other.enum_value())
    }
}

/// Trait for implementing a check for completion of a job that returns a response stream
pub trait JobMultiple {
    /// If the job has completed
    fn completed(&self) -> bool;
}
