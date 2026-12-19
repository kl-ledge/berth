//! Decoding of the server pushes (`PushMessage`).

use super::wire::{fields, Field, Value, WireError};

/// The first push field of a command status update.
const COMMAND_STATUS: u32 = 17;
/// The push field of a pending-request notice.
const PENDING_REQUEST: u32 = 18;
/// The push field of the account's assigned vehicles.
const ASSIGNED_VEHICLES: u32 = 19;
/// The push field of a data change event.
const DATA_CHANGE: u32 = 21;
/// The push field of a vehicle status update.
const VEHICLE_STATUS: u32 = 24;
/// The push field of a command capabilities update.
const CAPABILITIES: u32 = 27;

/// Command state: the car finished the command.
pub const COMMAND_FINISHED: i64 = 5;
/// Command state: the command failed.
pub const COMMAND_FAILED: i64 = 6;

/// One server push.
#[derive(Debug, Clone, PartialEq)]
pub enum Push {
    /// Vehicle status updates, to acknowledge with `sequence`.
    Status {
        /// Sequence number to acknowledge.
        sequence: i64,
        /// One update per car.
        cars: Vec<CarUpdate>,
    },
    /// Command status updates, to acknowledge with `sequence`.
    Command {
        /// Sequence number to acknowledge.
        sequence: i32,
        /// The statuses of the commands.
        statuses: Vec<CommandStatus>,
    },
    /// The server asks for the pending commands.
    PendingRequest,
    /// The account's vehicles, to acknowledge.
    AssignedVehicles,
    /// A data change event, to acknowledge with `sequence`.
    DataChange {
        /// Sequence number to acknowledge.
        sequence: i32,
    },
    /// The commands a car accepts changed, to acknowledge with `sequence`.
    Capabilities {
        /// Sequence number to acknowledge.
        sequence: i64,
    },
    /// Any other push, by its field number.
    Other(u32),
}

/// An attribute value with the time the car measured it.
#[derive(Debug, Clone, PartialEq)]
pub struct Measured<T> {
    /// The value.
    pub value: T,
    /// When the car measured it, in milliseconds since the Unix epoch.
    pub at_ms: Option<u64>,
}

/// What a push says about one car. A field is `None` when the push does not
/// carry it, or carries it with a status other than `VALID`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CarUpdate {
    /// The car's FIN or VIN.
    pub id: String,
    /// Whether this is a full update rather than a partial one.
    pub full: bool,
    /// State of charge, in percent.
    pub soc: Option<Measured<i64>>,
    /// Whether the car is charging.
    pub charging_active: Option<bool>,
    /// Charging status code (0 is charging).
    pub charging_status: Option<i64>,
    /// Charging power, in kW.
    pub charging_power_kw: Option<f64>,
    /// Minutes after midnight at which the charge ends.
    pub end_of_charge_minutes: Option<i64>,
    /// Weekday of the end of charge (-1 when not set).
    pub end_of_charge_weekday: Option<i64>,
    /// Electric range, in km.
    pub range_km: Option<i64>,
    /// Range at a full battery, in km.
    pub max_range_km: Option<i64>,
    /// Maximum state of charge of the selected program, in percent.
    pub max_soc: Option<i64>,
    /// The selected charge program.
    pub selected_program: Option<i64>,
    /// The charge programs as `(charge_program, max_soc)` pairs.
    pub programs: Option<Vec<(i64, i64)>>,
    /// Preconditioning "now" state.
    pub precond_now: Option<i64>,
    /// Whether preconditioning is active.
    pub precond_active_state: Option<bool>,
    /// The newest date among the attributes the update carries, whatever
    /// their status, the position's left out: when the car last sent
    /// anything, what the Mercedes me app shows as its update time. An
    /// attribute keeps the date of its last change, so the soc's date may be
    /// much older (spec, « Relevé ancien »).
    pub updated_at_ms: Option<u64>,
}

/// The status of one command.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandStatus {
    /// The id the app gave the request.
    pub request_id: String,
    /// The command type.
    pub kind: i64,
    /// The command state (see [`COMMAND_FINISHED`], [`COMMAND_FAILED`]).
    pub state: i64,
    /// Error codes, if any.
    pub errors: Vec<String>,
}

/// `AttributeStatus.VALID`: the only status whose value is the car's.
/// The others (1 `NOT_RECEIVED`, 3 `INVALID`, 4 `NOT_AVAILABLE`) come with
/// no value, which proto3 would read as 0.
const VALID: u64 = 0;

/// An attribute: field 1 holds the value, field 2 the metadata.
struct Attribute<'a> {
    value: Option<Value<'a>>,
    at_ms: Option<u64>,
    /// The metadata's status; `None` when it carries none, which is `VALID`.
    status: Option<u64>,
}

impl Attribute<'_> {
    /// Whether the value can be believed: no status, or `VALID`.
    fn valid(&self) -> bool {
        self.status.is_none_or(|status| status == VALID)
    }
}

fn attribute(buf: &[u8]) -> Result<Attribute<'_>, WireError> {
    let mut attr = Attribute {
        value: None,
        at_ms: None,
        status: None,
    };
    for field in fields(buf) {
        let field = field?;
        match (field.number, field.value) {
            (1, value) => attr.value = Some(value),
            (2, Value::Bytes(meta)) => (attr.at_ms, attr.status) = metadata(meta)?,
            _ => {}
        }
    }
    Ok(attr)
}

/// Metadata `{1 timestamp {1 seconds, 2 nanos}, 2 status}`: the timestamp
/// as milliseconds, and the status.
fn metadata(meta: &[u8]) -> Result<(Option<u64>, Option<u64>), WireError> {
    let (mut at_ms, mut status) = (None, None);
    for field in fields(meta) {
        match field? {
            Field {
                number: 1,
                value: Value::Bytes(timestamp),
            } => at_ms = timestamp_ms(timestamp)?,
            Field {
                number: 2,
                value: Value::Varint(v),
            } => status = Some(v),
            _ => {}
        }
    }
    Ok((at_ms, status))
}

/// A `Timestamp {1 seconds, 2 nanos}` as milliseconds.
fn timestamp_ms(timestamp: &[u8]) -> Result<Option<u64>, WireError> {
    let (mut seconds, mut nanos) = (0, 0);
    for part in fields(timestamp) {
        match part? {
            Field {
                number: 1,
                value: Value::Varint(v),
            } => seconds = v,
            Field {
                number: 2,
                value: Value::Varint(v),
            } => nanos = v,
            _ => {}
        }
    }
    Ok(seconds
        .checked_mul(1000)
        .and_then(|ms| ms.checked_add(nanos / 1_000_000)))
}

fn int(attr: &Attribute) -> i64 {
    match attr.value {
        Some(Value::Varint(v)) => v as i64,
        _ => 0,
    }
}

fn boolean(attr: &Attribute) -> bool {
    int(attr) != 0
}

fn double(attr: &Attribute) -> f64 {
    match attr.value {
        Some(Value::Fixed64(bits)) => f64::from_bits(bits),
        _ => 0.0,
    }
}

/// `charge_programs`: repeated `{1 charge_program, 2 max_soc}` in field 1.
fn programs(buf: &[u8], out: &mut Vec<(i64, i64)>) -> Result<(), WireError> {
    for field in fields(buf) {
        if let Field {
            number: 1,
            value: Value::Bytes(entry),
        } = field?
        {
            let (mut program, mut max_soc) = (0, 0);
            for part in fields(entry) {
                match part? {
                    Field {
                        number: 1,
                        value: Value::Varint(v),
                    } => program = v as i64,
                    Field {
                        number: 2,
                        value: Value::Varint(v),
                    } => max_soc = v as i64,
                    _ => {}
                }
            }
            out.push((program, max_soc));
        }
    }
    Ok(())
}

/// `precond_state`: field 1 holds a message whose field 1 is `activation_state`.
fn activation_state(buf: &[u8]) -> Result<Option<bool>, WireError> {
    for field in fields(buf) {
        if let Field {
            number: 1,
            value: Value::Bytes(inner),
        } = field?
        {
            for part in fields(inner) {
                if let Field {
                    number: 1,
                    value: Value::Varint(v),
                } = part?
                {
                    return Ok(Some(v != 0));
                }
            }
        }
    }
    Ok(None)
}

/// The attribute fields `car_update` reads. Of any other field only the date
/// is read, for [`CarUpdate::updated_at_ms`]; the position (164, 165, 166)
/// is skipped without being parsed.
const POSITION: [u32; 3] = [164, 165, 166];
/// The attribute fields `car_update` reads the value of.
const ATTRIBUTES: [u32; 13] = [27, 37, 49, 50, 95, 96, 138, 141, 171, 179, 183, 190, 196];

/// The update of one car. An attribute whose metadata says it has no valid
/// value is left `None`, so that a partial update keeps the last value.
fn car_update(buf: &[u8]) -> Result<CarUpdate, WireError> {
    let mut car = CarUpdate::default();
    for field in fields(buf) {
        let field = field?;
        if let Value::Bytes(b) = field.value {
            if field.number > 2 && !POSITION.contains(&field.number) {
                // Not every field is an attribute: one that does not read as
                // one gives no date and fails nothing.
                if let Some(at) = attribute(b).ok().and_then(|attr| attr.at_ms) {
                    car.updated_at_ms = Some(car.updated_at_ms.map_or(at, |was| was.max(at)));
                }
            }
        }
        match (field.number, field.value) {
            (1, Value::Bytes(id)) => car.id = String::from_utf8_lossy(id).into_owned(),
            (2, Value::Varint(v)) => car.full = v != 0,
            (number, Value::Bytes(b)) if ATTRIBUTES.contains(&number) => {
                let attr = attribute(b)?;
                if !attr.valid() {
                    continue;
                }
                match number {
                    27 => programs(b, car.programs.get_or_insert_with(Vec::new))?,
                    179 => car.precond_active_state = activation_state(b)?,
                    37 => car.charging_power_kw = Some(double(&attr)),
                    49 => car.charging_active = Some(boolean(&attr)),
                    50 => car.charging_status = Some(int(&attr)),
                    95 => car.end_of_charge_weekday = Some(int(&attr)),
                    96 => car.end_of_charge_minutes = Some(int(&attr)),
                    138 => car.max_soc = Some(int(&attr)),
                    141 => car.max_range_km = Some(int(&attr)),
                    171 => car.precond_now = Some(int(&attr)),
                    183 => car.range_km = Some(int(&attr)),
                    190 => car.selected_program = Some(int(&attr)),
                    196 => {
                        car.soc = Some(Measured {
                            value: int(&attr),
                            at_ms: attr.at_ms,
                        })
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    Ok(car)
}

/// `{1 sequence, 2 map {1 key, 2 VehicleStatusUpdate}}`.
fn status_push(buf: &[u8]) -> Result<Push, WireError> {
    let mut sequence = 0;
    let mut cars = Vec::new();
    for field in fields(buf) {
        match field? {
            Field {
                number: 1,
                value: Value::Varint(v),
            } => sequence = v as i64,
            Field {
                number: 2,
                value: Value::Bytes(entry),
            } => {
                let mut key = String::new();
                let mut update = None;
                for part in fields(entry) {
                    match part? {
                        Field {
                            number: 1,
                            value: Value::Bytes(k),
                        } => key = String::from_utf8_lossy(k).into_owned(),
                        Field {
                            number: 2,
                            value: Value::Bytes(u),
                        } => update = Some(car_update(u)?),
                        _ => {}
                    }
                }
                if let Some(mut car) = update {
                    if car.id.is_empty() {
                        car.id = key;
                    }
                    cars.push(car);
                }
            }
            _ => {}
        }
    }
    Ok(Push::Status { sequence, cars })
}

fn command_status(buf: &[u8]) -> Result<CommandStatus, WireError> {
    let mut status = CommandStatus {
        request_id: String::new(),
        kind: 0,
        state: 0,
        errors: Vec::new(),
    };
    for field in fields(buf) {
        match field? {
            Field {
                number: 2,
                value: Value::Bytes(id),
            } => status.request_id = String::from_utf8_lossy(id).into_owned(),
            Field {
                number: 4,
                value: Value::Bytes(error),
            } => {
                for part in fields(error) {
                    if let Field {
                        number: 1,
                        value: Value::Bytes(code),
                    } = part?
                    {
                        status
                            .errors
                            .push(String::from_utf8_lossy(code).into_owned());
                    }
                }
            }
            Field {
                number: 7,
                value: Value::Varint(v),
            } => status.kind = v as i64,
            Field {
                number: 8,
                value: Value::Varint(v),
            } => status.state = v as i64,
            _ => {}
        }
    }
    Ok(status)
}

/// Hands the value of each map entry `{1 key, 2 value}` of `buf` to `each`.
fn map_values<'a>(
    buf: &'a [u8],
    mut each: impl FnMut(&'a [u8]) -> Result<(), WireError>,
) -> Result<(), WireError> {
    for field in fields(buf) {
        if let Field {
            number: 2,
            value: Value::Bytes(value),
        } = field?
        {
            each(value)?;
        }
    }
    Ok(())
}

/// `{1 sequence, 2 map {1 vin, 2 {1 vin, 2 map {1 pid, 2 status}}}}`.
fn command_push(buf: &[u8]) -> Result<Push, WireError> {
    let mut sequence = 0;
    let mut statuses = Vec::new();
    for field in fields(buf) {
        match field? {
            Field {
                number: 1,
                value: Value::Varint(v),
            } => sequence = v as i32,
            Field {
                number: 2,
                value: Value::Bytes(by_vin),
            } => map_values(by_vin, |per_vin| {
                map_values(per_vin, |by_pid| {
                    map_values(by_pid, |status| {
                        statuses.push(command_status(status)?);
                        Ok(())
                    })
                })
            })?,
            _ => {}
        }
    }
    Ok(Push::Command { sequence, statuses })
}

/// The varint field `number` of `buf`, 0 when absent (proto3's default).
fn sequence(buf: &[u8], number: u32) -> Result<u64, WireError> {
    let mut found = 0;
    for field in fields(buf) {
        if let Field {
            number: n,
            value: Value::Varint(v),
        } = field?
        {
            if n == number {
                found = v;
            }
        }
    }
    Ok(found)
}

/// Decodes one server push frame.
pub fn decode_push(frame: &[u8]) -> Result<Push, WireError> {
    let mut first = None;
    for field in fields(frame) {
        let field = field?;
        match (field.number, field.value) {
            (COMMAND_STATUS, Value::Bytes(b)) => return command_push(b),
            (PENDING_REQUEST, Value::Bytes(_)) => return Ok(Push::PendingRequest),
            (ASSIGNED_VEHICLES, Value::Bytes(_)) => return Ok(Push::AssignedVehicles),
            // `DataChangeEvent.sequence_number` is field 3, an int32.
            (DATA_CHANGE, Value::Bytes(b)) => {
                return Ok(Push::DataChange {
                    sequence: sequence(b, 3)? as i32,
                })
            }
            // `CommandCapabilitiesUpdate.sequence_number` is field 1, an int64.
            (CAPABILITIES, Value::Bytes(b)) => {
                return Ok(Push::Capabilities {
                    sequence: sequence(b, 1)? as i64,
                })
            }
            (VEHICLE_STATUS, Value::Bytes(b)) => return status_push(b),
            (number, _) => {
                first.get_or_insert(number);
            }
        }
    }
    Ok(Push::Other(first.unwrap_or(0)))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn hex(text: &str) -> Vec<u8> {
        let text = text.trim();
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    fn status(fixture: &str) -> (i64, CarUpdate) {
        let Push::Status { sequence, mut cars } = decode_push(&hex(fixture)).unwrap() else {
            panic!("not a status push")
        };
        assert_eq!(cars.len(), 1);
        (sequence, cars.remove(0))
    }

    fn command(fixture: &str) -> (i32, CommandStatus) {
        let Push::Command {
            sequence,
            mut statuses,
        } = decode_push(&hex(fixture)).unwrap()
        else {
            panic!("not a command push")
        };
        assert_eq!(statuses.len(), 1);
        (sequence, statuses.remove(0))
    }

    const CHARGING: &str = include_str!("fixtures/vsu_charging.hex");

    #[test]
    fn charging_fixture_decodes() {
        let (sequence, car) = status(CHARGING);
        assert_eq!(sequence, 7);
        assert_eq!(car.id, "W1N0000000TEST001");
        assert!(car.full);
        assert_eq!(
            car.soc.as_ref().map(|m| (m.value, m.at_ms)),
            Some((72, Some(1_797_580_174_227)))
        );
        assert_eq!(car.charging_active, Some(true));
        assert_eq!(car.charging_power_kw, Some(10.4));
        assert_eq!(car.end_of_charge_minutes, Some(649));
        assert_eq!(car.end_of_charge_weekday, Some(3));
        assert_eq!((car.range_km, car.max_range_km), (Some(297), Some(414)));
        assert_eq!(car.selected_program, Some(3));
        assert_eq!(
            car.programs.as_deref(),
            Some(&[(0, 100), (1, 100), (2, 80), (3, 100)][..])
        );
        assert_eq!(
            (car.precond_now, car.precond_active_state),
            (Some(1), Some(true))
        );
    }

    #[test]
    fn charging_status_zero_is_present() {
        assert_eq!(status(CHARGING).1.charging_status, Some(0));
    }

    #[test]
    fn weekday_not_set_decodes() {
        let (sequence, car) = status(include_str!("fixtures/vsu_done.hex"));
        assert_eq!(sequence, 8);
        assert_eq!(car.end_of_charge_weekday, Some(-1));
        assert_eq!(car.precond_now, Some(0));
        assert_eq!(car.precond_active_state, None);
        assert_eq!(car.charging_status, Some(1));
        assert_eq!(car.charging_active, Some(false));
    }

    #[test]
    fn partial_fixture_is_not_full() {
        let (sequence, car) = status(include_str!("fixtures/vsu_partial.hex"));
        assert_eq!(sequence, 9);
        assert!(!car.full);
        assert_eq!(car.range_km, Some(290));
        assert_eq!(car.max_soc, Some(90));
        assert_eq!(car.charging_status, Some(3));
        assert_eq!(car.soc, None);
    }

    #[test]
    fn command_statuses_decode() {
        let rid = "11111111-2222-3333-4444-555555555555";
        let (sequence, status) = command(include_str!("fixtures/cmd_processing.hex"));
        assert_eq!((sequence, status.state), (2, 3));
        let (sequence, status) = command(include_str!("fixtures/cmd_finished.hex"));
        assert_eq!(sequence, 3);
        assert_eq!(status.request_id, rid);
        assert_eq!((status.kind, status.state), (400, COMMAND_FINISHED));
        assert!(status.errors.is_empty());
        let (sequence, status) = command(include_str!("fixtures/cmd_failed.hex"));
        assert_eq!((sequence, status.state), (4, COMMAND_FAILED));
        assert_eq!(status.errors, ["RIS_COULD_NOT_SEND_COMMAND"]);
    }

    #[test]
    fn pending_request_decodes() {
        assert_eq!(
            decode_push(&hex(include_str!("fixtures/pending_request.hex"))),
            Ok(Push::PendingRequest)
        );
    }

    #[test]
    fn malformed_position_field_is_skipped() {
        use crate::mercedes::wire::{put_bytes_field, put_varint_field};
        let mut soc = Vec::new();
        put_varint_field(&mut soc, 1, 55);
        let mut update = Vec::new();
        put_bytes_field(&mut update, 1, b"CAR");
        put_bytes_field(&mut update, 165, &[0x0a, 0x7f, 1]);
        put_bytes_field(&mut update, 196, &soc);
        let mut entry = Vec::new();
        put_bytes_field(&mut entry, 2, &update);
        let mut status = Vec::new();
        put_bytes_field(&mut status, 2, &entry);
        let mut frame = Vec::new();
        put_bytes_field(&mut frame, VEHICLE_STATUS, &status);
        let Push::Status { cars, .. } = decode_push(&frame).unwrap() else {
            panic!("not a status push")
        };
        assert_eq!(cars[0].soc.as_ref().map(|m| m.value), Some(55));
    }

    #[test]
    fn overflowing_timestamp_is_dropped() {
        use crate::mercedes::wire::{put_bytes_field, put_varint_field};
        let mut ts = Vec::new();
        put_varint_field(&mut ts, 1, u64::MAX);
        let mut meta = Vec::new();
        put_bytes_field(&mut meta, 1, &ts);
        let mut soc = Vec::new();
        put_varint_field(&mut soc, 1, 55);
        put_bytes_field(&mut soc, 2, &meta);
        let mut update = Vec::new();
        put_bytes_field(&mut update, 196, &soc);
        let car = car_update(&update).unwrap();
        assert_eq!(
            car.soc,
            Some(Measured {
                value: 55,
                at_ms: None
            })
        );
    }

    /// An attribute `{1 value, 2 metadata {1 {1 seconds}, 2 status}}`.
    fn dated(value: u64, seconds: u64, status: u64) -> Vec<u8> {
        use crate::mercedes::wire::{put_bytes_field, put_varint_field};
        let mut ts = Vec::new();
        put_varint_field(&mut ts, 1, seconds);
        let mut meta = Vec::new();
        put_bytes_field(&mut meta, 1, &ts);
        put_varint_field(&mut meta, 2, status);
        let mut attr = Vec::new();
        put_varint_field(&mut attr, 1, value);
        put_bytes_field(&mut attr, 2, &meta);
        attr
    }

    #[test]
    fn the_update_time_is_the_newest_date_of_any_attribute_but_the_position() {
        // Seen on the owner's car on 2026-12-19: the soc kept the date it last
        // changed (the evening before) while other attributes, and the app's
        // « mise à jour », said 07:32 that morning.
        use crate::mercedes::wire::put_bytes_field;
        let mut update = Vec::new();
        put_bytes_field(&mut update, 1, b"CAR");
        put_bytes_field(&mut update, 196, &dated(80, 1_797_617_987, 0));
        put_bytes_field(&mut update, 100, &dated(0, 1_797_663_060, 3));
        put_bytes_field(&mut update, 248, &dated(1, 1_797_663_151, 0));
        put_bytes_field(&mut update, 165, &dated(50, 1_797_670_000, 0));
        put_bytes_field(&mut update, 250, b"not an attribute \xff");
        let car = car_update(&update).unwrap();
        assert_eq!(
            car.soc.as_ref().and_then(|m| m.at_ms),
            Some(1_797_617_987_000)
        );
        assert_eq!(car.updated_at_ms, Some(1_797_663_151_000));
    }

    #[test]
    fn the_charging_fixture_was_updated_no_earlier_than_its_soc() {
        let (_, car) = status(CHARGING);
        let soc_at = car.soc.as_ref().and_then(|m| m.at_ms).unwrap();
        assert!(car.updated_at_ms.is_some_and(|at| at >= soc_at));
    }

    /// An attribute `{1 value, 2 metadata {2 status}}`, the status left out
    /// when `None`.
    fn attribute_with(value: u64, status: Option<u64>) -> Vec<u8> {
        use crate::mercedes::wire::{put_bytes_field, put_varint_field};
        let mut attr = Vec::new();
        put_varint_field(&mut attr, 1, value);
        if let Some(status) = status {
            let mut meta = Vec::new();
            put_varint_field(&mut meta, 2, status);
            put_bytes_field(&mut attr, 2, &meta);
        }
        attr
    }

    #[test]
    fn an_attribute_without_a_valid_status_is_absent() {
        use crate::mercedes::wire::{put_bytes_field, put_varint_field};
        let mut update = Vec::new();
        put_bytes_field(&mut update, 1, b"CAR");
        // soc NOT_AVAILABLE (4), weekday NOT_AVAILABLE, range VALID (0),
        // max range with no status at all, selected program INVALID (3),
        // precond_now NOT_RECEIVED (1).
        put_bytes_field(&mut update, 196, &attribute_with(0, Some(4)));
        put_bytes_field(&mut update, 95, &attribute_with(0, Some(4)));
        put_bytes_field(&mut update, 183, &attribute_with(250, Some(0)));
        put_bytes_field(&mut update, 141, &attribute_with(400, None));
        put_bytes_field(&mut update, 190, &attribute_with(0, Some(3)));
        put_bytes_field(&mut update, 171, &attribute_with(0, Some(1)));
        // charge_programs and precond_state carry their metadata in field 2 too.
        let mut entry = Vec::new();
        put_varint_field(&mut entry, 1, 0);
        put_varint_field(&mut entry, 2, 100);
        let mut programs = Vec::new();
        put_bytes_field(&mut programs, 1, &entry);
        let mut meta = Vec::new();
        put_varint_field(&mut meta, 2, 4);
        put_bytes_field(&mut programs, 2, &meta);
        put_bytes_field(&mut update, 27, &programs);
        let mut activation = Vec::new();
        put_varint_field(&mut activation, 1, 1);
        let mut precond = Vec::new();
        put_bytes_field(&mut precond, 1, &activation);
        put_bytes_field(&mut precond, 2, &meta);
        put_bytes_field(&mut update, 179, &precond);
        let car = car_update(&update).unwrap();
        assert_eq!(car.soc, None);
        assert_eq!(car.end_of_charge_weekday, None);
        assert_eq!(car.range_km, Some(250));
        assert_eq!(car.max_range_km, Some(400));
        assert_eq!(car.selected_program, None);
        assert_eq!(car.precond_now, None);
        assert_eq!(car.programs, None);
        assert_eq!(car.precond_active_state, None);
    }

    #[test]
    fn acknowledged_pushes_decode() {
        assert_eq!(
            decode_push(&hex(include_str!("fixtures/assigned_vehicles.hex"))),
            Ok(Push::AssignedVehicles)
        );
        assert_eq!(
            decode_push(&hex(include_str!("fixtures/data_change_5.hex"))),
            Ok(Push::DataChange { sequence: 5 })
        );
        assert_eq!(
            decode_push(&hex(include_str!("fixtures/capabilities_update_6.hex"))),
            Ok(Push::Capabilities { sequence: 6 })
        );
    }

    #[test]
    fn unknown_push_is_other() {
        assert_eq!(decode_push(&[0x08, 0x01]), Ok(Push::Other(1)));
    }

    #[test]
    fn truncated_frame_is_an_error() {
        let frame = hex(CHARGING);
        assert!(decode_push(&frame[..frame.len() / 2]).is_err());
    }
}
