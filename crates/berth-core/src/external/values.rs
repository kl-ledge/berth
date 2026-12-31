//! A widget's settings: what it declares, and which values are accepted.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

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
    /// One value out of a list.
    Choice {
        /// Value when none is stored.
        default: String,
        /// The values offered; never empty.
        options: Vec<ChoiceOption>,
    },
}

/// One entry of a choice setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoiceOption {
    /// Value stored.
    pub value: String,
    /// French label shown.
    pub label: String,
}

/// Whether `value` may be stored for `spec`.
pub fn accept(spec: &SettingSpec, value: &Value) -> bool {
    match &spec.kind {
        SettingKind::Text { .. } => value
            .as_str()
            .is_some_and(|text| text.chars().count() <= MAX_TEXT),
        SettingKind::Number { min, max, .. } => value.as_f64().is_some_and(|number| {
            min.is_none_or(|min| number >= min) && max.is_none_or(|max| number <= max)
        }),
        SettingKind::Date { .. } => value.as_str().is_some_and(is_date),
        SettingKind::Toggle { .. } => value.is_boolean(),
        SettingKind::Choice { options, .. } => value
            .as_str()
            .is_some_and(|chosen| options.iter().any(|option| option.value == chosen)),
    }
}

/// The value of every setting in `specs`: the stored one when it is accepted,
/// else the default. Stored keys no spec declares are left out.
pub fn effective(specs: &[SettingSpec], stored: &Values) -> Values {
    specs
        .iter()
        .map(|spec| {
            let value = stored.get(&spec.id).filter(|value| accept(spec, value));
            let value = value.cloned().unwrap_or_else(|| default_of(&spec.kind));
            (spec.id.clone(), value)
        })
        .collect()
}

fn default_of(kind: &SettingKind) -> Value {
    match kind {
        SettingKind::Text { default }
        | SettingKind::Date { default }
        | SettingKind::Choice { default, .. } => json!(default),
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
