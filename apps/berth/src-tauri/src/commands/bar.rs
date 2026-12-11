//! Commands of the top bar itself: its panel, its scale and fullscreen. The control
//! center's are in [`super::control`].

use berth_core::core::Refusal;
use berth_core::layout::WidgetKind;
use tauri::{AppHandle, WebviewWindow};

use crate::app;
use crate::bar;

/// Opens or closes the panel area of the calling bar window; another window's call
/// finds no bar under its label and changes nothing. Closing gives the foreground back
/// unless `give_back` is `false` (absent counts as `true`): the panel closes because it
/// opens a Windows Settings page, which must come forward.
#[tauri::command]
pub async fn bar_panel(app: AppHandle, window: WebviewWindow, open: bool, give_back: Option<bool>) {
    let label = window.label().to_owned();
    let give_back = give_back.unwrap_or(true);
    bar::later(&app, move |_| {
        if !open && !give_back {
            bar::close_panel(&label, bar::Choice::Page);
        } else {
            bar::set_panel(&label, open);
        }
    });
}

/// Whether Windows' acrylic is behind the calling bar window now; `false` for any other
/// window. Synchronous, so that Tauri runs it on the main thread, where the bars live.
#[tauri::command]
pub fn bar_glass(window: WebviewWindow) -> bool {
    bar::glass_of(window.label())
}

/// Sets the top bar scale in percent (snapped and clamped by the core); the reserved
/// space follows.
#[tauri::command]
pub async fn set_bar_pct(app: AppHandle, pct: u16) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_bar_pct(pct);
        Ok(())
    })
}

/// Sets the widgets shown in the middle of the bar, in bar order. Refused whole when one
/// name is not a widget kind; repeats are dropped by the core.
#[tauri::command]
pub async fn set_bar_widgets(app: AppHandle, kinds: Vec<String>) -> Result<(), Refusal> {
    let kinds = kinds
        .iter()
        .map(|kind| WidgetKind::parse(kind).ok_or(Refusal::BadKind))
        .collect::<Result<Vec<_>, _>>()?;
    app::intent(&app, |core| {
        core.set_bar_widgets(kinds);
        Ok(())
    })
}

/// Chooses whether a fullscreen window hides the bar on its monitor.
#[tauri::command]
pub async fn set_fullscreen_hides_bar(app: AppHandle, on: bool) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_fullscreen_hides_bar(on);
        Ok(())
    })
}
