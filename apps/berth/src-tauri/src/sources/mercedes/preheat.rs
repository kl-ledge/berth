//! The preheat command, from a click on a tile or the bar's menu: never sent
//! otherwise, never retried on its own.
//!
//! The command holds the source's link mutex from the token to the reading
//! that follows it, so the 5-minute reading never overlaps it; a click that
//! comes during a reading shows `sending` at once and waits for the reading
//! to end. The message carries the car's VIN; the status pushes are followed
//! by its FIN (spec, « Préchauffage »).

use std::time::Instant;

use berth_core::mercedes::{mask_id, start_preheat, stop_preheat, MercedesCar, Preheat, Session};
use serde_json::Value;
use uuid::Uuid;

use super::reading::{car_view, socket_failure, Failure, Link};
use super::shown::SENDING_HOLD;
use super::{settings, MercedesSource};
use crate::log;
use crate::mercedes_socket::{CarSocket, CommandEnd, COMMAND_TIMEOUT};
use crate::sources::Publisher;

/// Whether the payload `{ "on": bool }` asks to start (`true`) or stop.
///
/// # Errors
///
/// Any other payload.
pub(super) fn parse_on(payload: &Value) -> Result<bool, String> {
    match payload.as_object() {
        Some(fields) if fields.len() == 1 => fields.get("on").and_then(Value::as_bool),
        _ => None,
    }
    .ok_or_else(|| "preheat: the payload must be { \"on\": true | false }".to_owned())
}

/// How a command ended, as an action answers it.
enum Sent {
    /// The car finished it.
    Finished,
    /// It failed or went unanswered: the codes to answer with.
    Failed(String),
    /// Mercedes refused the login: the view turned reauth already.
    Refused,
}

/// Clears `in_flight` however the command ends, a panic included, so that a
/// later click is never refused for good.
struct InFlight<'a>(&'a MercedesSource);

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.shown().in_flight = false;
    }
}

impl MercedesSource {
    /// The `preheat` action: starts or stops preheating now.
    ///
    /// # Errors
    ///
    /// A bad payload, no account, a command already on its way, or the
    /// command's failure codes joined.
    pub(super) fn preheat(&self, payload: &Value) -> Result<Value, String> {
        let on = parse_on(payload)?;
        let publisher = self.publisher.get().ok_or("preheat: source not started")?;
        let car = match settings(publisher) {
            (Session::Active, Some(car)) => car,
            _ => return Err("preheat: not signed in".into()),
        };
        {
            let mut shown = self.shown();
            if shown.in_flight {
                return Err("preheat: a command is already on its way".into());
            }
            shown.in_flight = true;
            shown.preheat = None;
            shown.publish(publisher, Instant::now());
        }
        let _in_flight = InFlight(self);
        let sent = {
            let mut link = self.link();
            let sent = self.send(&mut link, publisher, &car, on);
            // Cleared under the link: a reading that comes next sees the end.
            let mut shown = self.shown();
            shown.in_flight = false;
            shown.preheat = match &sent {
                Sent::Finished => shown.preheat,
                Sent::Failed(_) => Some((Preheat::Failed, Instant::now())),
                Sent::Refused => None,
            };
            shown.publish(publisher, Instant::now());
            sent
        };
        match sent {
            Sent::Finished => Ok(Value::Null),
            Sent::Failed(codes) => Err(codes),
            Sent::Refused => Err(Failure::Refused.code().into()),
        }
    }

    /// Sends the command and follows it; after `FINISHED`, reads the car on
    /// the same connection until it shows the asked state, 60 s at most.
    fn send(&self, link: &mut Link, publisher: &Publisher, car: &MercedesCar, on: bool) -> Sent {
        let step = if on { "start" } else { "stop" };
        // The state read next must be this car's: another one may have been
        // chosen since the last reading.
        link.follow(&car.fin);
        let fail = |failure: Failure| {
            log::line(&format!("mercedes: preheat {step} -> {}", failure.code()));
            Sent::Failed(failure.code().into())
        };
        let access = match self.access(link) {
            Ok(access) => access,
            Err(Failure::Refused) => {
                log::line(&format!("mercedes: preheat {step} -> REFUSED"));
                self.refused(link, publisher);
                return Sent::Refused;
            }
            Err(failure) => return fail(failure),
        };
        let version = match self.http() {
            Ok(http) => http.app_version(),
            Err(failure) => return fail(failure),
        };
        let mut socket = match CarSocket::connect(&access, &version) {
            Ok(socket) => socket,
            Err(e) => return fail(socket_failure(link, &e)),
        };
        let request_id = Uuid::new_v4().to_string();
        let message = if on {
            start_preheat(&car.vin, &request_id)
        } else {
            stop_preheat(&car.vin, &request_id)
        };
        let vin = mask_id(&car.vin);
        let end = socket.command(
            &[&car.fin, &car.vin],
            message,
            &request_id,
            COMMAND_TIMEOUT,
            &mut link.state,
        );
        let codes = match end {
            Ok(CommandEnd::Finished) => None,
            Ok(CommandEnd::Failed(codes)) if codes.is_empty() => Some("FAILED".to_owned()),
            Ok(CommandEnd::Failed(codes)) => Some(codes.join(", ")),
            Ok(CommandEnd::TimedOut) => Some("TIMED_OUT".to_owned()),
            Err(e) => Some(socket_failure(link, &e).code().to_owned()),
        };
        if let Some(codes) = codes {
            log::line(&format!("mercedes: preheat {step} {vin} -> {codes}"));
            return Sent::Failed(codes);
        }
        log::line(&format!("mercedes: preheat {step} {vin} -> FINISHED"));
        let finished = Instant::now();
        self.shown().preheat = Some((Preheat::Sending, finished));
        let asked = if on { Preheat::On } else { Preheat::Off };
        let shows_asked =
            |link: &Link| link.has_state && car_view(link, car).preheat == Some(asked);
        while !shows_asked(link) {
            let Some(left) = SENDING_HOLD.checked_sub(finished.elapsed()) else {
                break;
            };
            if socket
                .read_state(&[&car.fin, &car.vin], &mut link.state, left)
                .is_err()
            {
                break;
            }
            link.has_state = true;
        }
        drop(socket);
        let shown_now = shows_asked(link);
        log::line(&format!(
            "mercedes: preheat {step} {vin} -> {}",
            if shown_now { "seen" } else { "not seen yet" }
        ));
        if link.has_state {
            if shown_now {
                self.shown().preheat = None;
            }
            self.show_reading(publisher, car_view(link, car));
        }
        Sent::Finished
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_payload_is_on_and_a_bool_only() {
        assert_eq!(parse_on(&json!({ "on": true })), Ok(true));
        assert_eq!(parse_on(&json!({ "on": false })), Ok(false));
        for bad in [
            json!({}),
            json!({ "on": "true" }),
            json!({ "on": 1 }),
            json!({ "on": true, "at": 3 }),
            json!(true),
            json!(null),
        ] {
            assert!(parse_on(&bad).is_err(), "{bad}");
        }
    }
}
