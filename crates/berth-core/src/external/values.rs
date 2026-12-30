//! A widget's settings: what it declares, and which values are accepted.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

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

/// Reads the `settings` array of a manifest; `None` when any entry is wrong.
pub(super) fn parse_settings(value: &Value) -> Option<Vec<SettingSpec>> {
    let specs: Vec<SettingSpec> = value
        .as_array()?
        .iter()
        .map(parse_setting)
        .collect::<Option<_>>()?;
    let mut ids = HashSet::new();
    let unique = specs.iter().all(|spec| ids.insert(spec.id.as_str()));
    unique.then_some(specs)
}

fn parse_setting(entry: &Value) -> Option<SettingSpec> {
    let default = entry.get("default")?;
    let text = || default.as_str().map(str::to_owned);
    let kind = match entry.get("type")?.as_str()? {
        "text" => SettingKind::Text { default: text()? },
        "number" => SettingKind::Number {
            default: default.as_f64()?,
            min: bound(entry, "min")?,
            max: bound(entry, "max")?,
        },
        "date" => SettingKind::Date { default: text()? },
        "toggle" => SettingKind::Toggle {
            default: default.as_bool()?,
        },
        "choice" => SettingKind::Choice {
            default: text()?,
            options: parse_options(entry.get("options")?)?,
        },
        _ => return None,
    };
    let menu = match entry.get("menu") {
        Some(menu) => menu.as_bool()?,
        None => false,
    };
    if menu
        && !matches!(
            kind,
            SettingKind::Toggle { .. } | SettingKind::Choice { .. }
        )
    {
        return None;
    }
    let spec = SettingSpec {
        id: non_empty(entry, "id").filter(|id| is_setting_id(id))?,
        label: non_empty(entry, "label")?,
        menu,
        kind,
    };
    accept(&spec, default).then_some(spec)
}

fn non_empty(entry: &Value, field: &str) -> Option<String> {
    let text = entry.get(field)?.as_str()?;
    (!text.trim().is_empty()).then(|| text.to_owned())
}

/// `^[a-z][A-Za-z0-9_-]{0,31}$`.
fn is_setting_id(id: &str) -> bool {
    id.len() <= 32
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// An optional bound: `Some(None)` when absent, `None` when it is not a number.
fn bound(entry: &Value, field: &str) -> Option<Option<f64>> {
    match entry.get(field) {
        Some(value) => value.as_f64().map(Some),
        None => Some(None),
    }
}

fn parse_options(value: &Value) -> Option<Vec<ChoiceOption>> {
    let options: Vec<ChoiceOption> = serde_json::from_value(value.clone()).ok()?;
    let mut seen = HashSet::new();
    let unique = options.iter().all(|o| seen.insert(o.value.as_str()));
    let blank = |text: &str| text.trim().is_empty();
    let filled = !options.iter().any(|o| blank(&o.value) || blank(&o.label));
    (!options.is_empty() && unique && filled).then_some(options)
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
