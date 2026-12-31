//! Commands of the installed widgets in the top bar: what the hidden page that runs their views
//! says ([`crate::external::bar_host`]), and what the bar's menu and the settings ask.

use berth_core::core::Refusal;
use berth_core::external::bar::{BadLine, BarLine};
use berth_core::external::installable;
use berth_core::layout::WidgetKind;
use serde::Deserialize;
use serde_json::Value;
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::app::{publish_snapshot_later, Shared};
use crate::external::bar_host::{self, Given};

fn kind_of(widget: &str) -> Result<WidgetKind, Refusal> {
    installable(widget).ok_or(Refusal::BadKind)
}

/// The view of `widget`, loaded with `revision` and `attempt`, returned `line`. One of a former
/// view is dropped, and a wrong one is logged by its field.
///
/// # Errors
///
/// [`Refusal::BadKind`] for a widget of Berth and an id no widget can have, as below.
#[tauri::command]
pub async fn external_bar_line(
    app: AppHandle,
    widget: String,
    revision: u32,
    attempt: u32,
    line: Value,
) -> Result<(), Refusal> {
    let given = Given {
        revision,
        attempt,
        line,
    };
    bar_host::give(&app, kind_of(&widget)?, given);
    Ok(())
}

/// Why a view gave no line.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    Threw,
    NoBar,
    TooLarge,
}

impl Why {
    fn line(self) -> &'static str {
        match self {
            Why::Threw => "its bar function failed",
            Why::NoBar => "view.js exports no bar function",
            Why::TooLarge => "its line is too large",
        }
    }
}

/// The view of `widget` gave no line, for the reason `why`, which is logged.
///
/// # Errors
///
/// As [`external_bar_line`].
#[tauri::command]
pub async fn external_bar_bad(
    app: AppHandle,
    widget: String,
    revision: u32,
    attempt: u32,
    why: Why,
) -> Result<(), Refusal> {
    bar_host::bad(&app, &kind_of(&widget)?, revision, attempt, why.line());
    Ok(())
}

/// Ends the process of the stuck view of `widget`, loaded with `revision` and `attempt`, in the
/// calling `window`; answers once it is gone or could not be ended. The view's frame must still
/// be there. The widget is shown as stopped only if the bar still runs that view of it.
///
/// # Errors
///
/// As [`external_bar_line`]. A widget whose folder is in error or gone is accepted: its last
/// view may still run.
#[tauri::command]
pub async fn external_stop_bar(
    app: AppHandle,
    window: WebviewWindow,
    widget: String,
    revision: u32,
    attempt: u32,
) -> Result<(), Refusal> {
    bar_host::stop(&app, &window, &kind_of(&widget)?, (revision, attempt)).await;
    Ok(())
}

/// The page has no frame left and no widget to run.
#[tauri::command]
pub async fn external_bar_idle(app: AppHandle) {
    bar_host::idle(&app);
}

/// Has the view of `widget`, which was ended, loaded again.
///
/// # Errors
///
/// As [`external_bar_line`].
#[tauri::command]
pub async fn external_bar_reload(app: AppHandle, widget: String) -> Result<(), Refusal> {
    let kind = kind_of(&widget)?;
    let changed = app.state::<Shared>().lock().bar_reload(&kind);
    if changed {
        publish_snapshot_later(&app);
    }
    Ok(())
}

/// Reads a line for the preview of `widget`, as the bar would; nothing is kept. `null` is
/// nothing to show.
///
/// # Errors
///
/// The field at fault.
#[tauri::command]
pub async fn external_bar_read(
    shared: State<'_, Shared>,
    widget: String,
    line: Value,
) -> Result<Option<BarLine>, BadLine> {
    let kind = installable(&widget).ok_or(BadLine { field: "bar" })?;
    shared.lock().read_bar_line(&kind, &line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_says_why_in_three_words() {
        let said = ["threw", "noBar", "tooLarge"].map(|why| {
            let why: Why = serde_json::from_value(why.into()).unwrap();
            why.line()
        });
        assert!(said[0].contains("failed") && said[1].contains("no bar"));
        assert!(said[2].contains("too large"));
        assert!(serde_json::from_value::<Why>("J-3".into()).is_err());
    }
}
