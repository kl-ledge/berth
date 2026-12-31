//! A widget's settings: what it declares, and which values are accepted.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::live;
use super::AccountField;
use crate::settings::Place;

mod parse;

pub(super) use parse::{parse_settings, parse_short};

/// Longest text value, in characters.
const MAX_TEXT: usize = 500;

/// Setting values by setting id.
pub type Values = BTreeMap<String, Value>;

/// One setting a widget declares.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingSpec {
    /// Key of the value.
    pub id: String,
    /// French label shown in the settings.
    pub label: String,
    /// Whether the tile's right click offers it too.
    pub menu: bool,
    /// A line that explains it, shown under the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    /// The values other settings must have for this one to be shown ([`hidden`]).
    #[serde(default, skip_serializing_if = "Values::is_empty")]
    pub when: Values,
    /// Type and default.
    #[serde(flatten)]
    pub kind: SettingKind,
}

/// The type of a setting, with its default.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum SettingKind {
    /// Free text.
    Text {
        /// Value when none is stored.
        default: String,
    },
    /// A number, optionally bounded.
    Number {
        /// Value when none is stored.
        default: f64,
        /// Smallest value accepted.
        #[serde(skip_serializing_if = "Option::is_none")]
        min: Option<f64>,
        /// Largest value accepted.
        #[serde(skip_serializing_if = "Option::is_none")]
        max: Option<f64>,
        /// Whether it is drawn as a slider; it then has both bounds.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        slider: bool,
        /// Distance between two values offered, 1 when absent. A value between two is accepted.
        #[serde(skip_serializing_if = "Option::is_none")]
        step: Option<f64>,
        /// Unit shown after the value.
        #[serde(skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
    /// A day, as `YYYY-MM-DD`.
    Date {
        /// Value when none is stored.
        default: String,
    },
    /// On or off.
    Toggle {
        /// Value when none is stored.
        default: bool,
    },
    /// One value out of a list, which is in the manifest or comes from the program.
    Choice {
        /// Value when none is stored; `None` when the list comes from the program.
        default: Option<String>,
        /// The values offered; empty only when they come from the program.
        options: Vec<ChoiceOption>,
        /// The name of the program's list.
        #[serde(
            rename = "optionsFrom",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        options_from: Option<String>,
    },
    /// A place: the weather's ([`WEATHER`]), one of its own, `{ name, lat, lon }`, or none,
    /// `null`.
    Place {
        /// What it is when none is stored.
        default: Option<PlaceDefault>,
    },
    /// A key the person types. Its value here is only whether it is there.
    Secret {
        /// Whether the widget works without it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    /// An account the program signs in to. Its value here is only whether it is.
    Account {
        /// What the person types, in this order.
        fields: Vec<AccountField>,
    },
    /// A line of the program, to read only. It has no value.
    Info {
        /// Its name among the program's lines.
        from: String,
    },
}

/// The value of a place that follows the weather's.
const WEATHER: &str = "weather";

/// Longest name of a place, in characters.
const MAX_PLACE: usize = 100;

/// What a place is before the person chose one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaceDefault {
    /// The weather's.
    Weather,
}

impl SettingSpec {
    /// Whether its values come from a list of the program: the person can then go back to
    /// having chosen nothing.
    pub(crate) fn is_from_program(&self) -> bool {
        matches!(
            self.kind,
            SettingKind::Choice {
                options_from: Some(_),
                ..
            }
        )
    }

    /// Whether it is kept by Windows, away from the other values.
    pub(crate) fn is_secret(&self) -> bool {
        matches!(
            self.kind,
            SettingKind::Secret { .. } | SettingKind::Account { .. }
        )
    }

    /// Whether it is a place.
    pub(super) fn is_place(&self) -> bool {
        matches!(self.kind, SettingKind::Place { .. })
    }
}

/// One entry of a choice setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoiceOption {
    /// Value stored.
    pub value: String,
    /// French label shown.
    pub label: String,
}

/// Whether `value` is one that `spec` may have. That of a secret is never stored.
pub fn accept(spec: &SettingSpec, value: &Value) -> bool {
    match &spec.kind {
        SettingKind::Text { .. } => value
            .as_str()
            .is_some_and(|text| text.chars().count() <= MAX_TEXT),
        SettingKind::Number { min, max, .. } => value.as_f64().is_some_and(|number| {
            min.is_none_or(|min| number >= min) && max.is_none_or(|max| number <= max)
        }),
        SettingKind::Date { .. } => value.as_str().is_some_and(is_date),
        SettingKind::Toggle { .. } | SettingKind::Secret { .. } | SettingKind::Account { .. } => {
            value.is_boolean()
        }
        // The program's list may not be there now, or no longer have it.
        SettingKind::Choice {
            options_from: Some(_),
            ..
        } => value.as_str().is_some_and(|chosen| {
            !chosen.trim().is_empty() && chosen.chars().count() <= live::MAX_CHARS
        }),
        SettingKind::Choice { options, .. } => value
            .as_str()
            .is_some_and(|chosen| options.iter().any(|option| option.value == chosen)),
        // `null` is no place, chosen by the person: it is not the default.
        SettingKind::Place { .. } => value.is_null() || value == WEATHER || is_own_place(value),
        SettingKind::Info { .. } => false,
    }
}

/// Whether `value` is `{ name, lat, lon }` and nothing more.
fn is_own_place(value: &Value) -> bool {
    let Some(fields) = value.as_object().filter(|fields| fields.len() == 3) else {
        return false;
    };
    let name = fields.get("name").and_then(Value::as_str);
    let within = |field: &str, most: f64| {
        let degrees = fields.get(field).and_then(Value::as_f64);
        degrees.is_some_and(|degrees| degrees.abs() <= most)
    };
    name.is_some_and(|name| !name.trim().is_empty() && name.chars().count() <= MAX_PLACE)
        && within("lat", 90.0)
        && within("lon", 180.0)
}

/// `values`, the [`effective`] ones, as the widget receives them: each place is `{ name, lat,
/// lon }`, the weather's being `weather`, or `null` when there is none or it was not `allowed`.
pub(crate) fn given(
    specs: &[SettingSpec],
    mut values: Values,
    allowed: bool,
    weather: Option<&Place>,
) -> Values {
    for spec in specs.iter().filter(|spec| spec.is_place()) {
        let Some(value) = values.get_mut(&spec.id) else {
            continue;
        };
        if !allowed {
            *value = Value::Null;
        } else if value == WEATHER {
            *value = weather.map_or(
                Value::Null,
                |p| json!({ "name": p.name, "lat": p.latitude, "lon": p.longitude }),
            );
        }
    }
    values
}

/// The value of every setting in `specs`: the stored one when it is accepted,
/// else the default. Stored keys no spec declares are left out, and so is a line of the program.
/// A secret is `false`: whether it is there is not among them.
pub fn effective(specs: &[SettingSpec], stored: &Values) -> Values {
    let valued = |spec: &&SettingSpec| !matches!(spec.kind, SettingKind::Info { .. });
    specs
        .iter()
        .filter(valued)
        .map(|spec| {
            let stored = stored.get(&spec.id).filter(|_| !spec.is_secret());
            let value = stored.filter(|value| accept(spec, value));
            let value = value.cloned().unwrap_or_else(|| default_of(&spec.kind));
            (spec.id.clone(), value)
        })
        .collect()
}

fn default_of(kind: &SettingKind) -> Value {
    match kind {
        SettingKind::Text { default } | SettingKind::Date { default } => json!(default),
        SettingKind::Choice { default, .. } => json!(default),
        SettingKind::Place { default } => json!(default),
        SettingKind::Info { .. } => Value::Null,
        SettingKind::Secret { .. } | SettingKind::Account { .. } => json!(false),
        SettingKind::Number { default, .. } => json!(default),
        SettingKind::Toggle { default } => json!(default),
    }
}

/// The settings of `specs` not shown now: a condition of their `when` does not hold in
/// `values`, the [`effective`] ones. Only values count, the one a hidden setting keeps too.
pub fn hidden(specs: &[SettingSpec], values: &Values) -> Vec<String> {
    let holds =
        |(id, wanted): (&String, &Value)| values.get(id).is_some_and(|value| same(value, wanted));
    specs
        .iter()
        .filter(|spec| !spec.when.iter().all(holds))
        .map(|spec| spec.id.clone())
        .collect()
}

/// Whether two values are equal, `1` and `1.0` included.
fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(a), Some(b)) => a == b,
        _ => a == b,
    }
}

fn is_date(text: &str) -> bool {
    let shaped = text.len() == 10
        && text.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        });
    if !shaped {
        return false;
    }
    let number = |range: std::ops::Range<usize>| text[range].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

#[cfg(test)]
mod tests;
