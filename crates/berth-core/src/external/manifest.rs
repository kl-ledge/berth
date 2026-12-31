//! `widget.json`: what a widget declares, and the French line shown when it is wrong.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::live::MAX_NAMES;
use super::path::is_plain_name;
use super::program::Program;
use super::text::is_shown;
use super::values::{parse_settings, parse_short, SettingKind, SettingSpec};
use super::BUILT_IN_KINDS;
use crate::layout::{Allowed, Size, WidgetKind};

/// Largest `widget.json` read, in bytes.
pub const MANIFEST_MAX_BYTES: usize = 64 * 1024;

/// The newest manifest format this build reads.
const FORMAT: u64 = 5;

/// The format that brought sizes in cells.
const CELL_SIZES_FORMAT: u64 = 2;

/// The format that brought a note, and settings with a slider, a help line or a condition.
const PAGE_FORMAT: u64 = 3;

/// The format that brought programs, places, and the settings a program fills.
const PROGRAM_FORMAT: u64 = 4;

/// The format that brought a line in the top bar.
const BAR_FORMAT: u64 = 5;

/// What [`PAGE_FORMAT`] brought to a setting.
const PAGE_FIELDS: [&str; 5] = ["help", "when", "slider", "step", "unit"];

/// The types of setting that [`PROGRAM_FORMAT`] brought.
const PROGRAM_TYPES: [&str; 4] = ["place", "info", "secret", "account"];

/// Longest `note`, in characters.
const MAX_NOTE: usize = 300;

/// Longest `hint` of `bar`, in characters.
const MAX_HINT: usize = 40;

/// The sizes every format may name.
const NAMED_SIZES: [&str; 3] = ["small", "wide", "large"];

/// A widget's manifest, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Manifest {
    /// Kind of the widget, equal to its folder's name.
    pub id: WidgetKind,
    /// Name shown in the gallery and the settings.
    pub name: String,
    /// One-line description.
    pub description: String,
    /// The author's version label.
    pub version: Option<String>,
    /// The author's name.
    pub author: Option<String>,
    /// SVG path on a 24 × 24 box.
    pub icon: Option<String>,
    /// Sizes the view supports.
    pub sizes: Allowed,
    /// Settings, in the order declared.
    pub settings: Vec<SettingSpec>,
    /// A sentence shown under the settings.
    pub note: Option<String>,
    /// The program it runs, once allowed.
    pub program: Option<Program>,
    /// What it says of its line in the top bar, if it gives one.
    pub bar: Option<BarSpec>,
}

/// What a manifest says of the widget's line in the top bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarSpec {
    /// What the line shows, in a few words.
    pub hint: String,
}

/// Why a manifest is refused. `Display` is the French line shown.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    /// Not a JSON object, or too large.
    #[error("widget.json n’est pas lisible.")]
    Unreadable,
    /// Written for a newer manifest format.
    #[error("Ce widget demande une version plus récente de Berth.")]
    NewerFormat,
    /// Asks for something this build lacks, such as `web` or a `secret` setting.
    #[error("« {0} » demande une version plus récente de Berth.")]
    Unsupported(&'static str),
    /// A required field is missing.
    #[error("widget.json : « {0} » est absent.")]
    Missing(&'static str),
    /// A field has a value that is not accepted.
    #[error("widget.json : « {0} » n’est pas valide.")]
    Invalid(&'static str),
    /// Sizes in cells, in a manifest that does not say format 2.
    #[error("widget.json : ces tailles demandent « \"format\": 2 ».")]
    SizesNeedFormat,
    /// A field of a newer format than the one the manifest says.
    #[error("widget.json : « {field} » demande « \"format\": {format} ».")]
    NeedsFormat {
        /// The field.
        field: &'static str,
        /// The format to write.
        format: u64,
    },
    /// A field of a setting has a value that is not accepted, or is absent.
    #[error("widget.json : réglage « {setting} » : « {field} » n’est pas valide.")]
    BadSetting {
        /// The setting's id, or its place in the list, from 1, when the id is wrong.
        setting: String,
        /// The field at fault.
        field: &'static str,
    },
    /// The id belongs to a widget shipped with Berth.
    #[error("« {0} » est un widget de Berth.")]
    BuiltIn(String),
    /// The id differs from the folder's name.
    #[error("widget.json : « id » doit être le nom du dossier.")]
    NotTheFolder,
}

/// Reads the `widget.json` found in the folder named `folder`.
///
/// Unknown fields are ignored. A `version`, `author` or `icon` that cannot be
/// used is dropped rather than refused.
///
/// # Errors
/// The first problem found: unreadable, newer format, unsupported feature, field of a
/// newer format, then `id`, `name`, `description`, `sizes`, `settings`, `note`,
/// `program` and `bar`.
pub fn parse_manifest(folder: &str, bytes: &[u8]) -> Result<Manifest, ManifestError> {
    parse(Some(folder), bytes)
}

/// Reads the `widget.json` of an archive, whose own folder may have any name: the widget
/// is then installed in the folder its `id` names.
///
/// # Errors
/// As [`parse_manifest`], without [`ManifestError::NotTheFolder`].
pub fn parse_packed(bytes: &[u8]) -> Result<Manifest, ManifestError> {
    parse(None, bytes)
}

fn parse(folder: Option<&str>, bytes: &[u8]) -> Result<Manifest, ManifestError> {
    let fields = read_object(bytes)?;
    let format = parse_format(&fields)?;
    check_supported(&fields)?;
    check_newer_fields(&fields, format)?;
    let id = parse_id(folder, &fields)?;
    let name = required_string(&fields, "name")?;
    let description = required_string(&fields, "description")?;
    let sizes = parse_sizes(&fields, format)?;
    let settings = match fields.get("settings") {
        Some(value) => parse_settings(value)?,
        None => Vec::new(),
    };
    let note = fields
        .get("note")
        .map(|note| parse_short(note, MAX_NOTE).ok_or(ManifestError::Invalid("note")))
        .transpose()?;
    let program = fields
        .get("program")
        .map(|path| path.as_str().and_then(Program::parse))
        .map(|program| program.ok_or(ManifestError::Invalid("program")))
        .transpose()?;
    let bar = fields.get("bar").map(parse_bar).transpose()?;
    check_filled(&settings, program.is_some())?;
    let optional = |field: &str| fields.get(field).and_then(Value::as_str).map(str::to_owned);
    Ok(Manifest {
        id,
        name,
        description,
        version: optional("version"),
        author: optional("author"),
        icon: optional("icon").filter(|path| is_svg_path(path)),
        sizes,
        settings,
        note,
        program,
        bar,
    })
}

fn parse_bar(value: &Value) -> Result<BarSpec, ManifestError> {
    let hint = value
        .get("hint")
        .and_then(|hint| parse_short(hint, MAX_HINT))
        .filter(|hint| is_shown(hint));
    let hint = hint.ok_or(ManifestError::Invalid("bar"))?;
    Ok(BarSpec { hint })
}

fn read_object(bytes: &[u8]) -> Result<Map<String, Value>, ManifestError> {
    if bytes.len() > MANIFEST_MAX_BYTES {
        return Err(ManifestError::Unreadable);
    }
    let json = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    serde_json::from_slice(json).map_err(|_| ManifestError::Unreadable)
}

/// The manifest's format, 1 when it says none.
fn parse_format(fields: &Map<String, Value>) -> Result<u64, ManifestError> {
    let Some(format) = fields.get("format") else {
        return Ok(1);
    };
    match format.as_u64() {
        Some(format @ 1..=FORMAT) => Ok(format),
        Some(newer) if newer > FORMAT => Err(ManifestError::NewerFormat),
        _ => Err(ManifestError::Invalid("format")),
    }
}

/// Refuses what a later Berth reads, whatever the format, rather than leaving it out.
fn check_supported(fields: &Map<String, Value>) -> Result<(), ManifestError> {
    if fields.contains_key("web") {
        return Err(ManifestError::Unsupported("web"));
    }
    Ok(())
}

/// Refuses the fields of a format newer than `format`, so that the author sees it before the
/// people whose Berth would leave them out.
fn check_newer_fields(fields: &Map<String, Value>, format: u64) -> Result<(), ManifestError> {
    let newer = [
        (PROGRAM_FORMAT, of_program_format(fields)),
        (BAR_FORMAT, fields.contains_key("bar").then_some("bar")),
    ];
    for (needed, field) in newer {
        if let Some(field) = field.filter(|_| format < needed) {
            return Err(ManifestError::NeedsFormat {
                field,
                format: needed,
            });
        }
    }
    if format >= PAGE_FORMAT {
        return Ok(());
    }
    let needs = |field| ManifestError::NeedsFormat {
        field,
        format: PAGE_FORMAT,
    };
    if fields.contains_key("note") {
        return Err(needs("note"));
    }
    let used = |setting: &Value| PAGE_FIELDS.into_iter().find(|f| setting.get(f).is_some());
    declared(fields)
        .iter()
        .find_map(used)
        .map_or(Ok(()), |field| Err(needs(field)))
}

/// The first thing in `fields` that [`PROGRAM_FORMAT`] brought.
fn of_program_format(fields: &Map<String, Value>) -> Option<&'static str> {
    if fields.contains_key("program") {
        return Some("program");
    }
    declared(fields).iter().find_map(|setting| {
        let kind = PROGRAM_TYPES
            .into_iter()
            .find(|kind| setting["type"] == *kind);
        kind.or_else(|| setting.get("optionsFrom").map(|_| "optionsFrom"))
    })
}

/// Refuses a setting that waits for a program, in a widget that has none, or for one list or
/// line more than [`MAX_NAMES`].
fn check_filled(settings: &[SettingSpec], has_program: bool) -> Result<(), ManifestError> {
    let (mut lists, mut lines) = (BTreeSet::new(), BTreeSet::new());
    // Windows does not tell the names of two secrets apart by their case.
    let mut secrets = BTreeSet::new();
    for spec in settings {
        if spec.is_secret() {
            let bad = |field| ManifestError::BadSetting {
                setting: spec.id.clone(),
                field,
            };
            if !has_program {
                return Err(bad("type"));
            }
            if !secrets.insert(spec.id.to_ascii_lowercase()) {
                return Err(bad("id"));
            }
        }
        let (names, name, field) = match &spec.kind {
            SettingKind::Info { from } => (&mut lines, from, "from"),
            SettingKind::Choice {
                options_from: Some(name),
                ..
            } => (&mut lists, name, "optionsFrom"),
            _ => continue,
        };
        names.insert(name);
        let field = match field {
            "from" if !has_program => "type",
            field => field,
        };
        if !has_program || names.len() > MAX_NAMES {
            return Err(ManifestError::BadSetting {
                setting: spec.id.clone(),
                field,
            });
        }
    }
    Ok(())
}

/// The entries of `settings`, none when it is not a list.
fn declared(fields: &Map<String, Value>) -> &[Value] {
    let settings = fields.get("settings").and_then(Value::as_array);
    settings.map_or(&[], Vec::as_slice)
}

fn required_string(
    fields: &Map<String, Value>,
    field: &'static str,
) -> Result<String, ManifestError> {
    let value = fields.get(field).ok_or(ManifestError::Missing(field))?;
    value
        .as_str()
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
        .ok_or(ManifestError::Invalid(field))
}

fn parse_id(
    folder: Option<&str>,
    fields: &Map<String, Value>,
) -> Result<WidgetKind, ManifestError> {
    let id = required_string(fields, "id")?;
    // `com1` has the shape of an id, but Windows makes no folder of that name.
    let kind = WidgetKind::parse(&id)
        .filter(|kind| is_plain_name(kind.as_str()))
        .ok_or(ManifestError::Invalid("id"))?;
    if BUILT_IN_KINDS.contains(&kind.as_str()) {
        return Err(ManifestError::BuiltIn(id));
    }
    if folder.is_some_and(|folder| folder != id) {
        return Err(ManifestError::NotTheFolder);
    }
    Ok(kind)
}

/// Reads `sizes`: a list, or an object with `min` and `max`. Sizes in cells need
/// [`CELL_SIZES_FORMAT`], so that an older Berth names its own age and not a bad field.
fn parse_sizes(fields: &Map<String, Value>, format: u64) -> Result<Allowed, ManifestError> {
    let value = fields.get("sizes").ok_or(ManifestError::Missing("sizes"))?;
    let (allowed, in_cells) = match value {
        Value::Array(items) => (parse_size_list(items), !items.iter().all(is_named_size)),
        Value::Object(ends) => (parse_size_range(ends), true),
        _ => (None, false),
    };
    let allowed = allowed.ok_or(ManifestError::Invalid("sizes"))?;
    if in_cells && format < CELL_SIZES_FORMAT {
        return Err(ManifestError::SizesNeedFormat);
    }
    Ok(allowed)
}

/// The sizes listed; `None` when there is none, or one is wrong or repeated.
fn parse_size_list(items: &[Value]) -> Option<Allowed> {
    let sizes = items.iter().map(parse_size).collect::<Option<Vec<_>>>()?;
    let repeated = sizes
        .iter()
        .enumerate()
        .any(|(i, size)| sizes[..i].contains(size));
    (!sizes.is_empty() && !repeated).then_some(Allowed::List(sizes))
}

/// The range from `min` to `max`; `None` when either is wrong or absent, or `min` is not
/// within `max`.
fn parse_size_range(ends: &Map<String, Value>) -> Option<Allowed> {
    let min = parse_size(ends.get("min")?)?;
    let max = parse_size(ends.get("max")?)?;
    min.within(max).then_some(Allowed::Range { min, max })
}

fn parse_size(value: &Value) -> Option<Size> {
    value.as_str()?.parse().ok()
}

fn is_named_size(value: &Value) -> bool {
    value.as_str().is_some_and(|s| NAMED_SIZES.contains(&s))
}

/// `^M[MmLlHhVvCcSsQqTtAaZz0-9 .,-]+$`: path data only, so it is safe in an attribute.
pub(super) fn is_svg_path(path: &str) -> bool {
    path.strip_prefix('M').is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_digit() || "MmLlHhVvCcSsQqTtAaZz .,-".contains(c))
    })
}

#[cfg(test)]
mod tests;
