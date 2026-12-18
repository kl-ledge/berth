//! The messages the Mercedes me app sends to the server.

use super::wire::{put_bytes_field, put_varint_field};

/// `ClientMessage` field: a command request.
const COMMAND_REQUEST: u32 = 3;
/// `ClientMessage` field: acknowledges a command status push.
const ACK_COMMAND: u32 = 19;
/// `ClientMessage` field: the answer to a pending-request push.
const PENDING_RESPONSE: u32 = 21;
/// `ClientMessage` field: acknowledges the assigned-vehicles push.
const ACK_ASSIGNED_VEHICLES: u32 = 23;
/// `ClientMessage` field: acknowledges a data change event.
const ACK_DATA_CHANGE: u32 = 26;
/// `ClientMessage` field: acknowledges a vehicle status push.
const ACK_STATUS: u32 = 28;
/// `ClientMessage` field: acknowledges a command capabilities update.
const ACK_CAPABILITIES: u32 = 30;

/// Preconditioning type "now".
const PRECOND_NOW: u64 = 3;

fn precond_request(vin: &str, request_id: &str, field: u32) -> Vec<u8> {
    let mut kind = Vec::new();
    put_varint_field(&mut kind, 2, PRECOND_NOW);
    let mut request = Vec::new();
    put_bytes_field(&mut request, 1, vin.as_bytes());
    put_bytes_field(&mut request, 7, request_id.as_bytes());
    put_bytes_field(&mut request, field, &kind);
    let mut out = Vec::new();
    put_bytes_field(&mut out, COMMAND_REQUEST, &request);
    out
}

/// Asks the car to start preheating now.
pub fn start_preheat(vin: &str, request_id: &str) -> Vec<u8> {
    precond_request(vin, request_id, 21)
}

/// Asks the car to stop preheating.
pub fn stop_preheat(vin: &str, request_id: &str) -> Vec<u8> {
    precond_request(vin, request_id, 22)
}

fn ack(field: u32, sequence: u64) -> Vec<u8> {
    let mut body = Vec::new();
    put_varint_field(&mut body, 1, sequence);
    let mut out = Vec::new();
    put_bytes_field(&mut out, field, &body);
    out
}

/// Acknowledges a vehicle status push by its sequence number.
pub fn ack_status(sequence: i64) -> Vec<u8> {
    ack(ACK_STATUS, sequence as u64)
}

/// Acknowledges a command status push by its sequence number.
pub fn ack_command(sequence: i32) -> Vec<u8> {
    ack(ACK_COMMAND, i64::from(sequence) as u64)
}

/// The empty answer to a pending-request push.
pub fn pending_response() -> Vec<u8> {
    let mut out = Vec::new();
    put_bytes_field(&mut out, PENDING_RESPONSE, &[]);
    out
}

/// Acknowledges the assigned-vehicles push: an empty message (`ba0100`,
/// what mbapi2020 sends).
pub fn ack_assigned_vehicles() -> Vec<u8> {
    let mut out = Vec::new();
    put_bytes_field(&mut out, ACK_ASSIGNED_VEHICLES, &[]);
    out
}

/// Acknowledges a data change event by its sequence number.
pub fn ack_data_change(sequence: i32) -> Vec<u8> {
    ack(ACK_DATA_CHANGE, i64::from(sequence) as u64)
}

/// Acknowledges a command capabilities update by its sequence number.
pub fn ack_capabilities(sequence: i64) -> Vec<u8> {
    ack(ACK_CAPABILITIES, sequence as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mercedes::push::tests::hex;

    #[test]
    fn messages_match_fixtures() {
        let rid = "11111111-2222-3333-4444-555555555555";
        assert_eq!(
            start_preheat("W1N9N00000TEST001", rid),
            hex(include_str!("fixtures/start_now.hex"))
        );
        assert_eq!(
            stop_preheat("W1N9N00000TEST001", rid),
            hex(include_str!("fixtures/stop_now.hex"))
        );
        assert_eq!(
            ack_status(7),
            hex(include_str!("fixtures/ack_status_7.hex"))
        );
        assert_eq!(
            ack_command(3),
            hex(include_str!("fixtures/ack_command_3.hex"))
        );
        assert_eq!(
            pending_response(),
            hex(include_str!("fixtures/pending_response.hex"))
        );
    }

    #[test]
    fn other_acknowledgements_match_fixtures() {
        assert_eq!(
            ack_assigned_vehicles(),
            hex(include_str!("fixtures/ack_assigned_vehicles.hex"))
        );
        assert_eq!(
            ack_data_change(5),
            hex(include_str!("fixtures/ack_data_change_5.hex"))
        );
        assert_eq!(
            ack_capabilities(6),
            hex(include_str!("fixtures/ack_capabilities_6.hex"))
        );
    }
}
