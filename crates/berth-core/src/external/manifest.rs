//! `widget.json`: what a widget declares, and the French line shown when it is wrong.

use serde_json::{Map, Value};

use super::path::is_plain_name;
use super::values::{parse_settings, SettingSpec};
use super::BUILT_IN_KINDS;
use crate::layout::{Allowed, Size, WidgetKind};

/// Largest `widget.json` read, in bytes.
pub const MANIFEST_MAX_BYTES: usize = 64 * 1024;

/// The newest manifest format this build reads.
const FORMAT: u64 = 2;

/// The format that brought sizes in cells.
const CELL_SIZES_FORMAT: u64 = 2;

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
    /// Asks for `program`, `web` or a `secret` setting, which this build lacks.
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
/// The first problem found: unreadable, newer format, unsupported feature, then
/// `id`, `name`, `description`, `sizes` and `settings`.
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
    let id = parse_id(folder, &fields)?;
    let name = required_string(&fields, "name")?;
    let description = required_string(&fields, "description")?;
    let sizes = parse_sizes(&fields, format)?;
    let settings = match fields.get("settings") {
        Some(value) => parse_settings(value).ok_or(ManifestError::Invalid("settings"))?,
        None => Vec::new(),
    };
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
    })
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

fn check_supported(fields: &Map<String, Value>) -> Result<(), ManifestError> {
    for field in ["program", "web"] {
        if fields.contains_key(field) {
            return Err(ManifestError::Unsupported(field));
        }
    }
    let secret = fields
        .get("settings")
        .and_then(Value::as_array)
        .is_some_and(|settings| settings.iter().any(|s| s["type"] == "secret"));
    if secret {
        return Err(ManifestError::Unsupported("secret"));
    }
    Ok(())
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
fn is_svg_path(path: &str) -> bool {
    path.strip_prefix('M').is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_digit() || "MmLlHhVvCcSsQqTtAaZz .,-".contains(c))
    })
}

#[cfg(test)]
mod tests;
