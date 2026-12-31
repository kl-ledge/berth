//! Reads the `settings` a manifest declares.

use std::collections::{BTreeSet, HashSet};

use serde::Deserialize;
use serde_json::Value;

use super::{accept, ChoiceOption, PlaceDefault, SettingKind, SettingSpec, Values};
use crate::external::{AccountField, ManifestError};

/// Longest `help`, in characters.
const MAX_HELP: usize = 200;
/// Longest `unit`, in characters.
const MAX_UNIT: usize = 8;
/// The fields of a `number` alone, which another type refuses.
const NUMBER_ONLY: [&str; 3] = ["slider", "step", "unit"];

/// A setting that cannot be read: the field at fault.
type Field = &'static str;

/// Reads the `settings` array of a manifest.
///
/// # Errors
/// [`ManifestError::Invalid`] when it is not an array or an id is repeated, else
/// [`ManifestError::BadSetting`] for the first wrong field.
pub(in crate::external) fn parse_settings(
    value: &Value,
) -> Result<Vec<SettingSpec>, ManifestError> {
    let whole = ManifestError::Invalid("settings");
    let Some(entries) = value.as_array() else {
        return Err(whole);
    };
    let mut specs: Vec<SettingSpec> = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let id = parse_id(entry).ok_or_else(|| ManifestError::BadSetting {
            setting: (index + 1).to_string(),
            field: "id",
        })?;
        if specs.iter().any(|spec| spec.id == id) {
            return Err(whole);
        }
        match parse_setting(&id, entry, &specs) {
            Ok(spec) => specs.push(spec),
            Err(field) => return Err(ManifestError::BadSetting { setting: id, field }),
        }
    }
    Ok(specs)
}

/// Reads one setting, `id`, declared after `before`.
fn parse_setting(id: &str, entry: &Value, before: &[SettingSpec]) -> Result<SettingSpec, Field> {
    let label = entry.get("label").and_then(filled).ok_or("label")?;
    let kind = parse_kind(entry)?;
    let menu = flag(entry, "menu")?;
    // The menu does not hear the program.
    let in_menu = matches!(
        kind,
        SettingKind::Toggle { .. }
            | SettingKind::Choice {
                options_from: None,
                ..
            }
    );
    if menu && !in_menu {
        return Err("menu");
    }
    let spec = SettingSpec {
        id: id.to_owned(),
        label,
        menu,
        help: short_text(entry, "help", MAX_HELP)?,
        when: parse_when(entry, before)?,
        kind,
    };
    if !has_default(&spec.kind) {
        return Ok(spec);
    }
    let default = entry.get("default").ok_or("default")?;
    if accept(&spec, default) {
        Ok(spec)
    } else {
        Err("default")
    }
}

/// Whether a setting must say its default. That of a place may be absent, and is read with it.
fn has_default(kind: &SettingKind) -> bool {
    !matches!(
        kind,
        SettingKind::Place { .. }
            | SettingKind::Info { .. }
            | SettingKind::Secret { .. }
            | SettingKind::Account { .. }
            | SettingKind::Choice {
                options_from: Some(_),
                ..
            }
    )
}

fn parse_kind(entry: &Value) -> Result<SettingKind, Field> {
    let kind = entry.get("type").and_then(Value::as_str).ok_or("type")?;
    if kind != "number" {
        if let Some(field) = NUMBER_ONLY.into_iter().find(|f| entry.get(f).is_some()) {
            return Err(field);
        }
    }
    if kind != "choice" && entry.get("optionsFrom").is_some() {
        return Err("optionsFrom");
    }
    for (field, of) in [("optional", "secret"), ("fields", "account")] {
        if kind != of {
            absent(entry, field)?;
        }
    }
    let default = entry.get("default").unwrap_or(&Value::Null);
    let text = || default.as_str().map(str::to_owned).ok_or("default");
    match kind {
        "text" => Ok(SettingKind::Text { default: text()? }),
        "number" => parse_number(entry, default.as_f64().ok_or("default")?),
        "date" => Ok(SettingKind::Date { default: text()? }),
        "toggle" => Ok(SettingKind::Toggle {
            default: default.as_bool().ok_or("default")?,
        }),
        "choice" if entry.get("optionsFrom").is_some() => {
            let options_from = Some(name(entry, "optionsFrom")?);
            absent(entry, "options")?;
            absent(entry, "default")?;
            Ok(SettingKind::Choice {
                default: None,
                options: Vec::new(),
                options_from,
            })
        }
        "choice" => Ok(SettingKind::Choice {
            default: Some(text()?),
            options: entry
                .get("options")
                .and_then(parse_options)
                .ok_or("options")?,
            options_from: None,
        }),
        "place" => {
            let default = entry.get("default").map(PlaceDefault::deserialize);
            let default = default.transpose().map_err(|_| "default")?;
            Ok(SettingKind::Place { default })
        }
        "info" => {
            absent(entry, "default")?;
            let from = name(entry, "from")?;
            Ok(SettingKind::Info { from })
        }
        "secret" => {
            absent(entry, "default")?;
            let optional = flag(entry, "optional")?;
            Ok(SettingKind::Secret { optional })
        }
        "account" => {
            absent(entry, "default")?;
            let fields = entry.get("fields").and_then(parse_fields).ok_or("fields")?;
            Ok(SettingKind::Account { fields })
        }
        _ => Err("type"),
    }
}

/// Reads what an account asks: a field or more, each once.
fn parse_fields(value: &Value) -> Option<Vec<AccountField>> {
    let fields = Vec::<AccountField>::deserialize(value).ok()?;
    let mut seen = BTreeSet::new();
    (!fields.is_empty() && fields.iter().all(|field| seen.insert(*field))).then_some(fields)
}

fn parse_number(entry: &Value, default: f64) -> Result<SettingKind, Field> {
    let (min, max) = (number(entry, "min")?, number(entry, "max")?);
    let slider = flag(entry, "slider")?;
    let step = number(entry, "step")?;
    if step.is_some_and(|step| step <= 0.0) {
        return Err("step");
    }
    if slider {
        let min = min.ok_or("min")?;
        let max = max.ok_or("max")?;
        if max <= min {
            return Err("max");
        }
        let on_a_step = |value: f64| {
            let steps = (value - min) / step.unwrap_or(1.0);
            (steps - steps.round()).abs() <= 1e-6
        };
        // The thumb could not reach its end.
        if !on_a_step(max) {
            return Err("step");
        }
        // The browser would move the thumb to the nearest step, away from the value kept.
        if !on_a_step(default) {
            return Err("default");
        }
    }
    Ok(SettingKind::Number {
        default,
        min,
        max,
        slider,
        step,
        unit: short_text(entry, "unit", MAX_UNIT)?,
    })
}

/// Reads `when`: only settings of `before`, so that no two wait for each other.
fn parse_when(entry: &Value, before: &[SettingSpec]) -> Result<Values, Field> {
    let Some(when) = entry.get("when") else {
        return Ok(Values::new());
    };
    let wanted = when.as_object().filter(|w| !w.is_empty()).ok_or("when")?;
    let known = wanted.iter().all(|(id, value)| {
        let mut named = before.iter().filter(|spec| !spec.is_place());
        named.any(|spec| spec.id == *id && accept(spec, value))
    });
    if !known {
        return Err("when");
    }
    Ok(wanted.clone().into_iter().collect())
}

fn parse_id(entry: &Value) -> Option<String> {
    entry.get("id").and_then(plain_name)
}

/// The name of what the program gives, which has the shape of an id.
fn name(entry: &Value, field: Field) -> Result<String, Field> {
    entry.get(field).and_then(plain_name).ok_or(field)
}

/// Refuses `field`, which has no meaning in this entry.
fn absent(entry: &Value, field: Field) -> Result<(), Field> {
    entry.get(field).map_or(Ok(()), |_| Err(field))
}

/// `value` when it is `^[a-z][A-Za-z0-9_-]{0,31}$`.
fn plain_name(value: &Value) -> Option<String> {
    let id = value.as_str()?;
    let shaped = id.len() <= 32
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    shaped.then(|| id.to_owned())
}

fn parse_options(value: &Value) -> Option<Vec<ChoiceOption>> {
    let options: Vec<ChoiceOption> = serde_json::from_value(value.clone()).ok()?;
    let mut seen = HashSet::new();
    let unique = options.iter().all(|o| seen.insert(o.value.as_str()));
    let blank = |text: &str| text.trim().is_empty();
    let filled = !options.iter().any(|o| blank(&o.value) || blank(&o.label));
    (!options.is_empty() && unique && filled).then_some(options)
}

/// `value` as a text that is not blank.
fn filled(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    (!text.trim().is_empty()).then(|| text.to_owned())
}

/// The optional text `field` of `entry`, of `max` characters at most and not blank.
fn short_text(entry: &Value, field: Field, max: usize) -> Result<Option<String>, Field> {
    entry
        .get(field)
        .map(|value| parse_short(value, max).ok_or(field))
        .transpose()
}

/// `value` as a text of `max` characters at most, not blank.
pub(in crate::external) fn parse_short(value: &Value, max: usize) -> Option<String> {
    filled(value).filter(|text| text.chars().count() <= max)
}

/// An optional boolean, `false` when absent.
fn flag(entry: &Value, field: Field) -> Result<bool, Field> {
    entry
        .get(field)
        .map_or(Ok(false), |value| value.as_bool().ok_or(field))
}

/// An optional number.
fn number(entry: &Value, field: Field) -> Result<Option<f64>, Field> {
    let Some(value) = entry.get(field) else {
        return Ok(None);
    };
    value.as_f64().map(Some).ok_or(field)
}
