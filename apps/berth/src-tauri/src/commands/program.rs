//! Commands of the external widgets' programs: the person's agreement and the page in the
//! settings, and what a tile reads from and asks of its own widget's program, which
//! [`crate::external::program`] runs.
//!
//! A tile never names a widget: Rust finds it from the calling window.

use berth_core::core::Refusal;
use berth_core::external::live::LiveView;
use berth_core::external::secret::Typed;
use berth_core::external::wire::Origin;
use berth_core::external::{installable, Access};
use berth_core::layout::WidgetKind;
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, State, WebviewWindow};

use super::external::blocking;
use crate::app;
use crate::external::program::{self, Programs};
use crate::external::{secrets, stop, withdraw};
use crate::windows;

/// Shown in a tile whose widget is gone.
const NO_WIDGET: &str = "Ce widget n’est plus installé.";

/// Shown when Windows keeps what an earlier widget of that name left: nothing is allowed.
const NOT_ALLOWED: &str = "Windows n’a pas supprimé les clés d’un ancien widget du même nom. Celui-ci n’est donc pas autorisé. Réessayez.";

/// Why an agreement was not given, or not wholly withdrawn: a code, or the French line shown.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum AccessError {
    /// The core refused.
    Refusal(Refusal),
    /// Windows refused something.
    Line(&'static str),
}

impl From<Refusal> for AccessError {
    fn from(refusal: Refusal) -> Self {
        Self::Refusal(refusal)
    }
}

fn kind_of(widget: &str) -> Result<WidgetKind, Refusal> {
    installable(widget).ok_or(Refusal::BadKind)
}

/// Allows `widget` what the person was shown, `seen`.
///
/// # Errors
///
/// [`Refusal::BadKind`] when no such widget is installed, [`Refusal::BadValue`] when it asks
/// for something else by now, or the French line shown when Windows does not delete what an
/// earlier widget left under its name. Nothing is allowed.
#[tauri::command]
pub async fn external_allow(
    app: AppHandle,
    widget: String,
    seen: Access,
) -> Result<(), AccessError> {
    let kind = kind_of(&widget)?;
    let allow = move || {
        let give = || app::intent(&app, |core| core.allow_external(&kind, &seen));
        Ok(secrets::admit(&app, &kind, give))
    };
    let given = blocking(allow).await.ok().flatten();
    given.ok_or(AccessError::Line(NOT_ALLOWED))??;
    Ok(())
}

/// Withdraws the agreement given to `widget`: its program ends at once, and its keys and
/// accounts are deleted.
///
/// # Errors
///
/// [`Refusal::BadKind`] for an id no installed widget can have, or the French line shown when
/// Windows does not delete all of them, or refuses the settings without the agreement; it is
/// withdrawn all the same.
#[tauri::command]
pub async fn external_forbid(app: AppHandle, widget: String) -> Result<(), AccessError> {
    let kind = kind_of(&widget)?;
    let withdraw = move || {
        let mut saved = false;
        let erased = secrets::erase(&app, &kind, || {
            let withdrawn = app::change_on_disk(&app, |core| core.forbid_external(&kind));
            saved = withdrawn.is_ok();
        });
        Ok((erased, saved))
    };
    let (erased, saved) = blocking(withdraw).await.unwrap_or_default();
    withdraw::line(erased, saved).map_or(Ok(()), |line| Err(AccessError::Line(line)))
}

/// Keeps the key `value` for the setting `key` of `widget`, in Windows' Credential Manager.
///
/// # Errors
///
/// The French line shown, never the key.
#[tauri::command]
pub async fn external_secret_set(
    app: AppHandle,
    widget: String,
    key: String,
    value: String,
) -> Result<(), String> {
    let kind = kind_of(&widget).map_err(|_| NO_WIDGET)?;
    blocking(move || secrets::set(&app, &kind, &key, value)).await
}

/// Deletes the key kept for the setting `key` of `widget`.
///
/// # Errors
///
/// The French line shown.
#[tauri::command]
pub async fn external_secret_clear(
    app: AppHandle,
    widget: String,
    key: String,
) -> Result<(), String> {
    let kind = kind_of(&widget).map_err(|_| NO_WIDGET)?;
    blocking(move || secrets::clear(&app, &kind, &key)).await
}

/// Has the program of `widget` sign in to its account `key` with what the person typed, a
/// minute at most, while its page is open.
///
/// # Errors
///
/// The French line shown under the form: the program's own error, or ours.
#[tauri::command]
pub async fn external_sign_in(
    app: AppHandle,
    widget: String,
    key: String,
    fields: Typed,
) -> Result<(), String> {
    let kind = kind_of(&widget).map_err(|_| NO_WIDGET)?;
    secrets::sign_in(app, kind, key, fields).await
}

/// Signs `widget` out of its account `key`.
///
/// # Errors
///
/// The French line shown.
#[tauri::command]
pub async fn external_sign_out(app: AppHandle, widget: String, key: String) -> Result<(), String> {
    let kind = kind_of(&widget).map_err(|_| NO_WIDGET)?;
    blocking(move || secrets::sign_out(&app, &kind, &key)).await
}

/// Starts the program of `widget` again, after it gave up.
///
/// # Errors
///
/// As [`external_forbid`].
#[tauri::command]
pub async fn external_restart(
    programs: State<'_, Programs>,
    widget: String,
) -> Result<(), Refusal> {
    programs.retry(kind_of(&widget)?);
    Ok(())
}

/// Opens the log of the program of `widget`.
///
/// # Errors
///
/// The French line shown.
#[tauri::command]
pub async fn external_open_log(widget: String) -> Result<(), String> {
    let kind = kind_of(&widget).map_err(|_| NO_WIDGET)?;
    blocking(move || program::open_log(&kind)).await
}

/// Says whose page the settings window shows, `None` for none: its program runs meanwhile.
/// Without effect once that window is closed.
///
/// # Errors
///
/// As [`external_forbid`].
#[tauri::command]
pub async fn external_page(
    programs: State<'_, Programs>,
    widget: Option<String>,
) -> Result<(), Refusal> {
    let kind = widget.map(|widget| kind_of(&widget)).transpose()?;
    programs.set_page(kind);
    Ok(())
}

/// The last data of the program of the widget whose page is open.
#[tauri::command]
pub async fn external_page_data(
    app: AppHandle,
    programs: State<'_, Programs>,
) -> Result<Option<Value>, ()> {
    let page = programs.page();
    Ok(page.and_then(|kind| programs.data(&app, &kind)))
}

/// The lists and lines that the program of `widget` gives its page, by name, none while it
/// does not run, and the names of its accounts.
///
/// # Errors
///
/// As [`external_forbid`].
#[tauri::command]
pub async fn external_live(
    programs: State<'_, Programs>,
    widget: String,
) -> Result<LiveView, Refusal> {
    Ok(programs.live(&kind_of(&widget)?))
}

/// The last data of the program of the calling tile's widget.
#[tauri::command]
pub async fn external_data(
    app: AppHandle,
    window: WebviewWindow,
    programs: State<'_, Programs>,
) -> Result<Option<Value>, ()> {
    Ok(shown_by(&app, &window).and_then(|kind| programs.data(&app, &kind)))
}

/// Asks the program of the calling tile's widget for `name`, and gives its reply.
///
/// # Errors
///
/// The French line for the view: the program's own error, or that it did not answer.
#[tauri::command]
pub async fn external_action(
    app: AppHandle,
    window: WebviewWindow,
    programs: State<'_, Programs>,
    name: String,
    payload: Value,
) -> Result<Value, String> {
    let kind = shown_by(&app, &window).ok_or(NO_WIDGET)?;
    programs.action(kind, Origin::Tile, name, payload).await
}

/// Starts the program of the calling tile's widget again, after it gave up.
#[tauri::command]
pub async fn external_restart_tile(
    app: AppHandle,
    window: WebviewWindow,
    programs: State<'_, Programs>,
) -> Result<(), ()> {
    if let Some(kind) = shown_by(&app, &window) {
        programs.retry(kind);
    }
    Ok(())
}

/// The installed widget that the tile `window` shows.
fn shown_by(app: &AppHandle, window: &WebviewWindow) -> Option<WidgetKind> {
    let id = windows::tile_of(window.label())?;
    installable(&stop::kind_of(app, id)?)
}
