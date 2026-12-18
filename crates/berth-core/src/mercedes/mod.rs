//! The unofficial Mercedes me app protocol, as far as Berth speaks it.
//!
//! These modules are pure: they decode the protobuf frames the Mercedes me
//! websocket pushes and encode the replies the app sends, with no I/O. The
//! field numbers come from the message definitions of ReneNulschDE/mbapi2020
//! (MIT licence), checked against the fixtures in `fixtures/`, which Google's
//! protobuf runtime serialized from the same definitions.
//!
//! The vehicle position fields (164, 165, 166) are never decoded: they are
//! skipped as unknown fields.

pub mod client;
pub mod push;
pub mod wire;

pub use client::{ack_command, ack_status, pending_response, start_preheat, stop_preheat};
pub use push::{
    decode_push, CarUpdate, CommandStatus, Measured, Push, COMMAND_FAILED, COMMAND_FINISHED,
};
pub use wire::WireError;
