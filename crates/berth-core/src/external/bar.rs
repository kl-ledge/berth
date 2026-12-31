//! The line a widget gives the top bar: what its view returned, checked. It is data that
//! Berth draws, never HTML.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::manifest::is_svg_path;

/// Largest line, in bytes of JSON.
const MAX_BYTES: usize = 16 * 1024;

/// Most parts of a line, and most entries of its menu.
const MAX_PARTS: usize = 8;
const MAX_ENTRIES: usize = 12;

/// Longest text shown, and longest name of an action, in characters.
const MAX_TEXT: usize = 200;
const MAX_ACTION: usize = 64;

/// Longest path of an icon, in bytes.
const MAX_ICON: usize = 2 * 1024;

/// The colour of a part, by what it means.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    /// The bar's own ink.
    #[default]
    Normal,
    /// The secondary ink.
    Soft,
    /// The accent the person chose.
    Accent,
    /// Something went well.
    Success,
    /// Something to look at.
    Warning,
    /// Something went wrong.
    Error,
}

/// One part of a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BarPart {
    /// A drawing.
    Icon {
        /// SVG path on a 24 × 24 box.
        icon: String,
        /// Its colour.
        tone: Tone,
    },
    /// Some text.
    Text {
        /// The text.
        text: String,
        /// Its colour.
        tone: Tone,
        /// Whether it is bolder.
        strong: bool,
        /// Whether it is cut first when there is no room.
        shrink: bool,
    },
    /// A short text in a pill.
    Badge {
        /// The text.
        badge: String,
        /// Its colour.
        tone: Tone,
    },
}

/// An entry of the line's menu, which asks the widget's program for an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BarEntry {
    /// The text shown.
    pub label: String,
    /// The name of the action.
    pub action: String,
    /// What goes with it, as the view gave it.
    pub payload: Value,
    /// SVG path on a 24 × 24 box.
    pub icon: Option<String>,
    /// Whether it is shown and cannot be chosen.
    pub disabled: bool,
}

/// What a widget shows in the bar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BarLine {
    /// From left to right; one at least.
    pub parts: Vec<BarPart>,
    /// The text of its tooltip.
    pub title: Option<String>,
    /// The entries of its menu.
    pub menu: Vec<BarEntry>,
}

/// Where a widget of the bar stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "line", rename_all = "lowercase")]
pub enum BarState {
    /// It gave no line yet: its icon and its name are shown.
    #[default]
    Waiting,
    /// Its last good line.
    Shown(BarLine),
    /// It has nothing to show.
    Hidden,
    /// Its view was stuck and ended; the person can load it again.
    Stopped,
}

/// What a view returned.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    /// The line.
    pub line: BarLine,
    /// Whether it asks for the eye, if it is new.
    pub flash: bool,
}

/// A line that is refused. It names the field at fault and never what it holds, which may be
/// private.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("« {field} » is not valid")]
pub struct BadLine {
    /// The field; `bar` for the whole.
    pub field: &'static str,
}

/// Reads what the `bar` function of a view returned; `None` is nothing to show. Unknown fields
/// are ignored.
///
/// # Errors
///
/// The first field at fault: one wrong value refuses the whole line.
pub fn read(value: &Value) -> Result<Option<Read>, BadLine> {
    let fields = match value {
        Value::Null => return Ok(None),
        Value::Object(fields) if value.to_string().len() <= MAX_BYTES => fields,
        _ => return Err(BadLine { field: "bar" }),
    };
    let parts = list(fields, "parts", MAX_PARTS)?;
    if parts.is_empty() {
        return Err(BadLine { field: "parts" });
    }
    let line = BarLine {
        parts: parts.iter().map(part).collect::<Result<_, _>>()?,
        title: optional(fields, "title", |title| text(title, MAX_TEXT))?,
        menu: match fields.get("menu") {
            Some(_) => list(fields, "menu", MAX_ENTRIES)?
                .iter()
                .map(entry)
                .collect::<Result<_, _>>()?,
            None => Vec::new(),
        },
    };
    let flash = flag(fields, "flash")?;
    Ok(Some(Read { line, flash }))
}

fn part(value: &Value) -> Result<BarPart, BadLine> {
    let bad = BadLine { field: "parts" };
    let fields = value.as_object().ok_or(bad)?;
    let mut kinds = ["icon", "text", "badge"]
        .into_iter()
        .filter(|kind| fields.contains_key(*kind));
    let (Some(kind), None) = (kinds.next(), kinds.next()) else {
        return Err(bad);
    };
    let tone = optional(fields, "tone", |tone| Tone::deserialize(tone).ok())?.unwrap_or_default();
    if kind != "text" {
        let of_text = ["strong", "shrink"].into_iter();
        if let Some(field) = of_text.into_iter().find(|f| fields.contains_key(*f)) {
            return Err(BadLine { field });
        }
    }
    Ok(match kind {
        "icon" => BarPart::Icon {
            icon: required(fields, "icon", icon)?,
            tone,
        },
        "text" => BarPart::Text {
            text: required(fields, "text", |value| text(value, MAX_TEXT))?,
            tone,
            strong: flag(fields, "strong")?,
            shrink: flag(fields, "shrink")?,
        },
        _ => BarPart::Badge {
            badge: required(fields, "badge", |value| text(value, MAX_TEXT))?,
            tone,
        },
    })
}

fn entry(value: &Value) -> Result<BarEntry, BadLine> {
    let fields = value.as_object().ok_or(BadLine { field: "menu" })?;
    Ok(BarEntry {
        label: required(fields, "label", |value| text(value, MAX_TEXT))?,
        action: required(fields, "action", |value| text(value, MAX_ACTION))?,
        payload: fields.get("payload").cloned().unwrap_or_default(),
        icon: optional(fields, "icon", icon)?,
        disabled: flag(fields, "disabled")?,
    })
}

type Fields = Map<String, Value>;

/// The list `field`, of `max` values at most.
fn list<'a>(fields: &'a Fields, field: &'static str, max: usize) -> Result<&'a [Value], BadLine> {
    let list = fields.get(field).and_then(Value::as_array);
    list.filter(|list| list.len() <= max)
        .map(Vec::as_slice)
        .ok_or(BadLine { field })
}

/// `field` as `read` takes it; one that is there and is not taken is wrong, `null` included.
fn optional<T>(
    fields: &Fields,
    field: &'static str,
    read: impl FnOnce(&Value) -> Option<T>,
) -> Result<Option<T>, BadLine> {
    let value = fields.get(field);
    value
        .map(|value| read(value).ok_or(BadLine { field }))
        .transpose()
}

fn required<T>(
    fields: &Fields,
    field: &'static str,
    read: impl FnOnce(&Value) -> Option<T>,
) -> Result<T, BadLine> {
    optional(fields, field, read)?.ok_or(BadLine { field })
}

/// An optional boolean, `false` when absent.
fn flag(fields: &Fields, field: &'static str) -> Result<bool, BadLine> {
    Ok(optional(fields, field, Value::as_bool)?.unwrap_or_default())
}

/// A text of 1 to `max` characters.
fn text(value: &Value, max: usize) -> Option<String> {
    let text = value.as_str()?;
    (1..=max)
        .contains(&text.chars().count())
        .then(|| text.to_owned())
}

fn icon(value: &Value) -> Option<String> {
    let path = value.as_str()?;
    (path.len() <= MAX_ICON && is_svg_path(path)).then(|| path.to_owned())
}

#[cfg(test)]
mod tests;
