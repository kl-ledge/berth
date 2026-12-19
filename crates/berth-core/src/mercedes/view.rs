//! The car state kept from the pushes, and the view the tile gets.

use serde::{Deserialize, Serialize};

use super::push::CarUpdate;

/// What Berth knows about the car, merged from the pushes.
#[derive(Debug, Default, Clone)]
pub struct CarState {
    car: CarUpdate,
}

impl CarState {
    /// Merges an update: a full update replaces the state, a partial one
    /// overwrites only the fields it carries.
    pub fn apply(&mut self, update: &CarUpdate) {
        if update.full {
            self.car = update.clone();
            return;
        }
        let car = &mut self.car;
        if !update.id.is_empty() {
            car.id.clone_from(&update.id);
        }
        macro_rules! merge {
            ($($field:ident),* $(,)?) => {
                $(if update.$field.is_some() {
                    car.$field.clone_from(&update.$field);
                })*
            };
        }
        merge!(
            soc,
            charging_active,
            charging_status,
            charging_power_kw,
            end_of_charge_minutes,
            end_of_charge_weekday,
            range_km,
            max_range_km,
            max_soc,
            selected_program,
            programs,
            precond_now,
            precond_active_state,
        );
        if let Some(at) = update.updated_at_ms {
            car.updated_at_ms = Some(car.updated_at_ms.map_or(at, |was| was.max(at)));
        }
    }
}

/// Whether the tile has something to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ViewState {
    /// No account is linked yet.
    Unset,
    /// Signed in, and no reading has given values yet.
    Waiting,
    /// The values are up to date.
    Ready,
    /// The account must sign in again.
    Reauth,
}

/// The charge, as the tile shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Charge {
    /// The car is charging.
    Charging,
    /// The charge is done.
    Done,
    /// The charge is paused.
    Paused,
    /// The cable is plugged and the car is not charging.
    Plugged,
    /// The cable is unplugged.
    Unplugged,
    /// The charge failed.
    Error,
}

/// The selected charge program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Program {
    /// The standard program.
    Standard,
    /// Charge at once.
    Instant,
    /// The home program.
    Home,
    /// The work program.
    Work,
}

/// The preheating, as the tile shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Preheat {
    /// Not preheating.
    Off,
    /// A command is on its way.
    Sending,
    /// Preheating.
    On,
    /// The last command failed.
    Failed,
}

/// What the tile displays.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MercedesView {
    /// Whether the values can be shown.
    pub state: ViewState,
    /// A short name for the car.
    pub car: String,
    /// State of charge, in percent.
    pub soc: Option<i64>,
    /// The charge.
    pub charge: Option<Charge>,
    /// Charging power, in kW; only while charging.
    pub power_kw: Option<f64>,
    /// End of the charge as `HH:MM`; only while charging.
    pub end_time: Option<String>,
    /// Whether the charge ends on another day than today.
    pub end_day: bool,
    /// Electric range, in km.
    pub range_km: Option<i64>,
    /// Charge limit, in percent.
    pub limit: Option<i64>,
    /// The selected program.
    pub program: Option<Program>,
    /// The preheating.
    pub preheat: Option<Preheat>,
    /// Whether preheating can be started from Berth.
    pub preheat_available: bool,
    /// When the car measured the state of charge, in ms since the Unix epoch.
    pub measured_at: Option<u64>,
    /// When Berth last heard from the car, in ms since the Unix epoch.
    pub fetched_at: Option<u64>,
    /// While waiting: the last reading failed (« Pas de réponse »). Absent
    /// from a view cached before it existed.
    #[serde(default)]
    pub unreachable: bool,
    /// When the car last sent anything, in ms since the Unix epoch: the age
    /// the tile shows, as the Mercedes me app does. Absent from a view cached
    /// before it existed.
    #[serde(default)]
    pub updated_at: Option<u64>,
}

/// What `view` needs besides the car state.
#[derive(Debug, Clone)]
pub struct ViewContext {
    /// The short name of the car.
    pub car: String,
    /// The time of the last push, in ms since the Unix epoch.
    pub fetched_at_ms: u64,
    /// Today's weekday, 0 being Monday.
    pub today_weekday: i64,
    /// Whether preheating can be started from Berth.
    pub preheat_available: bool,
    /// A preheat state Berth knows better than the car, if any.
    pub preheat_override: Option<Preheat>,
}

fn charge(car: &CarUpdate) -> Option<Charge> {
    match car.charging_status {
        Some(0 | 5 | 6 | 9 | 10 | 11 | 13 | 14) => Some(Charge::Charging),
        Some(1) => Some(Charge::Done),
        Some(2) => Some(Charge::Paused),
        Some(3) => Some(Charge::Unplugged),
        Some(4) => Some(Charge::Error),
        Some(8 | 12) => Some(Charge::Plugged),
        _ if car.charging_active == Some(true) => Some(Charge::Charging),
        _ => None,
    }
}

fn program(code: i64) -> Option<Program> {
    match code {
        0 => Some(Program::Standard),
        1 => Some(Program::Instant),
        2 => Some(Program::Home),
        3 => Some(Program::Work),
        _ => None,
    }
}

fn preheat(car: &CarUpdate) -> Option<Preheat> {
    if car.precond_now == Some(1) || car.precond_active_state == Some(true) {
        Some(Preheat::On)
    } else if car.precond_now.is_some() || car.precond_active_state.is_some() {
        Some(Preheat::Off)
    } else {
        None
    }
}

/// The minutes of a day: an end of charge at or past it is not a time.
const MINUTES_PER_DAY: i64 = 24 * 60;

/// Builds the view of a car state.
pub fn view(state: &CarState, ctx: &ViewContext) -> MercedesView {
    let car = &state.car;
    let charge = charge(car);
    let charging = charge == Some(Charge::Charging);
    let end_time = car
        .end_of_charge_minutes
        .filter(|m| charging && (0..MINUTES_PER_DAY).contains(m))
        .map(|m| format!("{:02}:{:02}", m / 60, m % 60));
    let end_day = end_time.is_some()
        && car
            .end_of_charge_weekday
            .is_some_and(|d| d >= 0 && d != ctx.today_weekday);
    let limit = car
        .selected_program
        .and_then(|selected| {
            car.programs
                .as_ref()?
                .iter()
                .find(|(p, _)| *p == selected)
                .map(|(_, soc)| *soc)
        })
        .or(car.max_soc);
    MercedesView {
        state: ViewState::Ready,
        car: ctx.car.clone(),
        soc: car.soc.as_ref().map(|m| m.value),
        charge,
        power_kw: car.charging_power_kw.filter(|_| charging),
        end_time,
        end_day,
        range_km: car.range_km,
        limit,
        program: car.selected_program.and_then(program),
        preheat: ctx.preheat_override.or_else(|| preheat(car)),
        preheat_available: ctx.preheat_available,
        measured_at: car.soc.as_ref().and_then(|m| m.at_ms),
        fetched_at: Some(ctx.fetched_at_ms),
        unreachable: false,
        updated_at: car.updated_at_ms,
    }
}

/// The view before any account is linked.
pub fn unset_view() -> MercedesView {
    MercedesView {
        state: ViewState::Unset,
        car: short_name(None),
        soc: None,
        charge: None,
        power_kw: None,
        end_time: None,
        end_day: false,
        range_km: None,
        limit: None,
        program: None,
        preheat: None,
        preheat_available: false,
        measured_at: None,
        fetched_at: None,
        unreachable: false,
        updated_at: None,
    }
}

/// The view of a signed-in account before any reading gave values: the
/// car's name and nothing else.
pub fn waiting_view(car: &str) -> MercedesView {
    MercedesView {
        state: ViewState::Waiting,
        car: car.to_owned(),
        ..unset_view()
    }
}

/// The same values, flagged as needing a new sign-in.
pub fn reauth(view: MercedesView) -> MercedesView {
    MercedesView {
        state: ViewState::Reauth,
        preheat: None,
        ..view
    }
}

/// The first two words of the model description, else `"Mercedes"`.
pub fn short_name(baumuster_description: Option<&str>) -> String {
    let name = baumuster_description
        .map(|d| d.split_whitespace().take(2).collect::<Vec<_>>().join(" "))
        .unwrap_or_default();
    if name.is_empty() {
        "Mercedes".to_owned()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mercedes::push::tests::hex;
    use crate::mercedes::{decode_push, Push};

    fn update(fixture: &str) -> CarUpdate {
        let Push::Status { mut cars, .. } = decode_push(&hex(fixture)).unwrap() else {
            panic!("not a status push")
        };
        cars.remove(0)
    }

    fn state(fixtures: &[&str]) -> CarState {
        let mut state = CarState::default();
        for fixture in fixtures {
            state.apply(&update(fixture));
        }
        state
    }

    const CHARGING: &str = include_str!("fixtures/vsu_charging.hex");
    const DONE: &str = include_str!("fixtures/vsu_done.hex");
    const PARTIAL: &str = include_str!("fixtures/vsu_partial.hex");

    fn ctx(today_weekday: i64) -> ViewContext {
        ViewContext {
            car: "EQA 250+".into(),
            fetched_at_ms: 1_797_580_200_000,
            today_weekday,
            preheat_available: true,
            preheat_override: None,
        }
    }

    #[test]
    fn charging_view() {
        let v = view(&state(&[CHARGING]), &ctx(3));
        assert_eq!(v.state, ViewState::Ready);
        assert_eq!(v.soc, Some(72));
        assert_eq!(v.charge, Some(Charge::Charging));
        assert_eq!(v.power_kw, Some(10.4));
        assert_eq!(v.end_time.as_deref(), Some("10:49"));
        assert!(!v.end_day);
        assert_eq!(v.range_km, Some(297));
        assert_eq!(v.limit, Some(100));
        assert_eq!(v.program, Some(Program::Work));
        assert_eq!(v.preheat, Some(Preheat::On));
        assert_eq!(v.measured_at, Some(1_797_580_174_227));
        assert_eq!(v.fetched_at, Some(1_797_580_200_000));
    }

    #[test]
    fn done_view() {
        let v = view(&state(&[DONE]), &ctx(3));
        assert_eq!(v.charge, Some(Charge::Done));
        assert_eq!(v.power_kw, None);
        assert_eq!(v.end_time, None);
        assert_eq!(v.limit, Some(80));
        assert_eq!(v.program, Some(Program::Home));
        assert_eq!(v.preheat, Some(Preheat::Off));
        assert!(!v.end_day);
    }

    #[test]
    fn end_on_another_day() {
        assert!(view(&state(&[CHARGING]), &ctx(2)).end_day);
    }

    #[test]
    fn partial_update_merges() {
        let v = view(&state(&[CHARGING, PARTIAL]), &ctx(3));
        assert_eq!(v.range_km, Some(290));
        assert_eq!(v.charge, Some(Charge::Unplugged));
        assert_eq!(v.soc, Some(72));
        assert_eq!(v.limit, Some(100));
    }

    #[test]
    fn full_update_replaces() {
        let v = view(&state(&[CHARGING, DONE]), &ctx(3));
        assert_eq!(v.soc, Some(80));
        assert_eq!(v.charge, Some(Charge::Done));
    }

    #[test]
    fn max_soc_is_the_fallback_limit() {
        assert_eq!(view(&state(&[PARTIAL]), &ctx(3)).limit, Some(90));
    }

    #[test]
    fn preheat_override_wins_until_cleared() {
        let s = state(&[CHARGING]);
        let mut c = ctx(3);
        c.preheat_override = Some(Preheat::Sending);
        assert_eq!(view(&s, &c).preheat, Some(Preheat::Sending));
        c.preheat_override = None;
        assert_eq!(view(&s, &c).preheat, Some(Preheat::On));
    }

    #[test]
    fn an_end_time_outside_the_day_is_not_shown() {
        for (minutes, shown) in [
            (0, Some("00:00")),
            (1439, Some("23:59")),
            (1440, None),
            (-1, None),
            (i64::MAX, None),
        ] {
            let mut s = state(&[CHARGING]);
            s.car.end_of_charge_minutes = Some(minutes);
            let v = view(&s, &ctx(2));
            assert_eq!(v.end_time.as_deref(), shown, "{minutes}");
            assert_eq!(v.end_day, shown.is_some(), "{minutes}");
        }
    }

    #[test]
    fn charging_active_without_status_is_charging() {
        let car = CarUpdate {
            charging_active: Some(true),
            ..CarUpdate::default()
        };
        assert_eq!(charge(&car), Some(Charge::Charging));
        let car = CarUpdate {
            charging_status: Some(7),
            ..CarUpdate::default()
        };
        assert_eq!(charge(&car), None);
    }

    #[test]
    fn reauth_view_keeps_values() {
        let v = reauth(view(&state(&[CHARGING]), &ctx(3)));
        assert_eq!(v.state, ViewState::Reauth);
        assert_eq!(v.soc, Some(72));
        assert_eq!(v.preheat, None);
    }

    #[test]
    fn unset_view_is_empty() {
        let v = unset_view();
        assert_eq!(v.state, ViewState::Unset);
        assert_eq!(v.soc, None);
    }

    #[test]
    fn waiting_view_names_the_car_and_has_no_values() {
        let v = waiting_view("EQA 250+");
        assert_eq!((v.state, v.car.as_str()), (ViewState::Waiting, "EQA 250+"));
        assert_eq!((v.soc, v.preheat, v.unreachable), (None, None, false));
        let json = serde_json::to_value(&v).unwrap();
        assert_eq!(
            (&json["state"], &json["unreachable"]),
            (&serde_json::json!("waiting"), &serde_json::json!(false))
        );
    }

    #[test]
    fn a_view_cached_before_unreachable_existed_still_reads() {
        let mut json = serde_json::to_value(view(&state(&[CHARGING]), &ctx(3))).unwrap();
        json.as_object_mut().unwrap().remove("unreachable");
        json.as_object_mut().unwrap().remove("updatedAt");
        let back: MercedesView = serde_json::from_value(json).unwrap();
        assert_eq!(
            (back.soc, back.unreachable, back.updated_at),
            (Some(72), false, None)
        );
    }

    #[test]
    fn a_partial_update_keeps_the_newest_update_time() {
        let mut state = state(&[CHARGING]);
        let full_at = state.car.updated_at_ms.unwrap();
        let older = CarUpdate {
            id: "W1N0000000TEST001".into(),
            updated_at_ms: Some(full_at - 1000),
            ..CarUpdate::default()
        };
        state.apply(&older);
        assert_eq!(view(&state, &ctx(3)).updated_at, Some(full_at));
        let newer = CarUpdate {
            updated_at_ms: Some(full_at + 1000),
            ..older
        };
        state.apply(&newer);
        assert_eq!(view(&state, &ctx(3)).updated_at, Some(full_at + 1000));
    }

    #[test]
    fn short_names() {
        assert_eq!(short_name(Some("EQA 250+ Luxury Line")), "EQA 250+");
        assert_eq!(short_name(Some("EQE")), "EQE");
        assert_eq!(short_name(None), "Mercedes");
    }

    #[test]
    fn view_json_keys() {
        let json = serde_json::to_value(view(&state(&[CHARGING]), &ctx(3))).unwrap();
        let mut keys: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        let mut expected = [
            "state",
            "car",
            "soc",
            "charge",
            "powerKw",
            "endTime",
            "endDay",
            "rangeKm",
            "limit",
            "program",
            "preheat",
            "preheatAvailable",
            "measuredAt",
            "fetchedAt",
            "unreachable",
            "updatedAt",
        ];
        expected.sort();
        assert_eq!(keys, expected);
        assert_eq!(json["charge"], "charging");
        let back: MercedesView = serde_json::from_value(json).unwrap();
        assert_eq!(back.soc, Some(72));
    }
}
