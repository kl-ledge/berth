//! The settings window: created once on a page, then hidden and shown; an opening
//! asked while it is open switches its page ([`SettingsJump`]) and may light the
//! page's target card.

use std::sync::atomic::{AtomicIsize, Ordering};

use berth_core::layout::WidgetKind;
use berth_shell::WindowHandle;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::surface;

use super::later;

/// Label of the settings window.
pub(crate) const SETTINGS_LABEL: &str = "settings";

/// The settings window's handle, 0 until it is created. Kept here because reading it
/// from Tauri off the main thread waits on that thread; the window is hidden, never
/// destroyed, so the handle stays valid.
static SETTINGS_HANDLE: AtomicIsize = AtomicIsize::new(0);

/// The settings window's handle, once it was created; it may be hidden. Any thread.
pub(crate) fn settings_handle() -> Option<WindowHandle> {
    let handle = SETTINGS_HANDLE.load(Ordering::Relaxed);
    (handle != 0).then_some(WindowHandle(handle))
}

/// Whether Berth may place `window`, by keyboard or by mouse: another program's window
/// ([`berth_shell::placeable`]), or the settings window, the only one of Berth's that is
/// placed as an application's. Any thread.
pub(crate) fn placeable(window: WindowHandle) -> bool {
    berth_shell::placeable(window, settings_handle())
}

/// Event that switches the open settings window to another page; its payload is a
/// [`SettingsJump`]: `{"page":"weather","highlight":true}`.
const SETTINGS_PAGE_EVENT: &str = "berth://settings-page";

/// A page of the settings window.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SettingsPage {
    /// Surfaces.
    #[default]
    Appearance,
    /// Top bar size.
    TopBar,
    /// Dock size, spacing and magnification.
    Dock,
    /// Widget scale, lock, gallery.
    Widgets,
    /// The weather widget's place.
    Weather,
    /// The aircraft widget's position, radius and key.
    Aircraft,
    /// The League of Legends widget's queue.
    Lol,
    /// The Mercedes widget's account and car.
    Mercedes,
    /// Behaviour around other windows: fullscreen.
    Windows,
    /// Start with Windows, quit.
    General,
    /// Version.
    About,
}

impl SettingsPage {
    fn as_str(self) -> &'static str {
        match self {
            SettingsPage::Appearance => "appearance",
            SettingsPage::TopBar => "topbar",
            SettingsPage::Dock => "dock",
            SettingsPage::Widgets => "widgets",
            SettingsPage::Weather => "weather",
            SettingsPage::Aircraft => "aircraft",
            SettingsPage::Lol => "lol",
            SettingsPage::Mercedes => "mercedes",
            SettingsPage::Windows => "windows",
            SettingsPage::General => "general",
            SettingsPage::About => "about",
        }
    }
}

/// What is meant on the page the settings window goes to; both are on Widgets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SettingsTarget {
    /// The section of this installed widget's settings.
    External(WidgetKind),
    /// Installing a widget.
    Install,
}

impl SettingsTarget {
    /// Whether the target may be passed on: a widget's id has the shape of a kind.
    pub fn is_valid(&self) -> bool {
        match self {
            SettingsTarget::External(kind) => WidgetKind::parse(kind.as_str()).is_some(),
            SettingsTarget::Install => true,
        }
    }
}

/// Where the settings window goes, whether the page's target card is lit (a widget
/// menu's « Réglages de X… ») and what is meant on it. The open window's view receives it whole.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsJump {
    /// The page to show.
    pub page: SettingsPage,
    /// Whether the page's target card is lit.
    pub highlight: bool,
    /// What is meant on the page, if anything in particular.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<SettingsTarget>,
}

impl From<SettingsPage> for SettingsJump {
    fn from(page: SettingsPage) -> SettingsJump {
        SettingsJump {
            page,
            highlight: false,
            target: None,
        }
    }
}

/// What [`open_settings`] does with the settings window.
#[derive(Debug, PartialEq, Eq)]
enum SettingsOpening {
    /// Create it for this jump.
    Create(SettingsJump),
    /// Show and focus the existing window; send it this jump, if any.
    Show(Option<SettingsJump>),
}

/// A new window opens on `jump` (Appearance, unlit, by default); an open one switches
/// to `jump`, or keeps its own page without one.
fn settings_opening(exists: bool, jump: Option<SettingsJump>) -> SettingsOpening {
    if exists {
        SettingsOpening::Show(jump)
    } else {
        SettingsOpening::Create(jump.unwrap_or_default())
    }
}

/// The query of a new window's address after `view=settings&`: `page=<page>`, plus
/// `&highlight=1` when the target card is lit, then `&external=<id>` or `&install=1`
/// for a [`SettingsTarget`].
fn settings_query(jump: &SettingsJump) -> String {
    let highlight = if jump.highlight { "&highlight=1" } else { "" };
    let target = match &jump.target {
        Some(SettingsTarget::External(kind)) => format!("&external={}", kind.as_str()),
        Some(SettingsTarget::Install) => "&install=1".into(),
        None => String::new(),
    };
    format!("page={}{highlight}{target}", jump.page.as_str())
}

/// Margin kept free around the settings window, each way, on a small work area.
const SETTINGS_MARGIN: f64 = 48.0;

/// The settings window's logical size: the mockup's 1200 × 800, shrunk to the work area
/// (`work_width` × `work_height`, logical) minus [`SETTINGS_MARGIN`] each way.
fn settings_size(work_width: f64, work_height: f64) -> (f64, f64) {
    (
        1200f64.min(work_width - SETTINGS_MARGIN),
        800f64.min(work_height - SETTINGS_MARGIN),
    )
}

/// The smallest logical size the user may give the settings window: the left column's 480
/// and a page wide enough for its longest choice (« Masquer le dock »), or the opening size on a work area smaller than that.
fn settings_min_size(work_width: f64, work_height: f64) -> (f64, f64) {
    let (width, height) = settings_size(work_width, work_height);
    (940f64.min(width), 560f64.min(height))
}

/// The primary monitor's logical work size, or the mockup size when no monitor is primary.
pub(super) fn primary_work_size() -> (f64, f64) {
    berth_shell::monitors()
        .into_iter()
        .find(|m| m.primary)
        .map(|m| (m.work.2 as f64 / m.dpi_scale, m.work.3 as f64 / m.dpi_scale))
        .unwrap_or((1200.0, 800.0))
}

/// Shows and focuses the settings window on `jump`, creating it if needed (see
/// [`settings_opening`]); an open window receives the whole jump on [`SETTINGS_PAGE_EVENT`].
/// The window is frameless and transparent: the view draws a card with rounded corners.
/// Main thread only.
pub fn open_settings(app: &AppHandle, jump: Option<SettingsJump>) {
    let window = app.get_webview_window(SETTINGS_LABEL);
    match settings_opening(window.is_some(), jump) {
        SettingsOpening::Show(jump) => {
            let Some(window) = window else { return };
            if let Some(jump) = jump {
                if let Err(e) = window.emit_to(SETTINGS_LABEL, SETTINGS_PAGE_EVENT, jump) {
                    crate::log::line(&format!("settings window: {e}"));
                }
            }
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
            // Berth's own windows raise no window-list event: the dock lists it now.
            crate::dock::running::refresh(app);
        }
        SettingsOpening::Create(jump) => {
            if let Err(e) = create_settings(app, jump) {
                crate::log::line(&format!("settings window: {e}"));
            }
        }
    }
}

/// Opens the settings window, focused, on `jump`, at [`settings_size`] of the primary
/// monitor's work area, dressed for the « Transparence » slider as the popups are
/// (`popup::follow`, at every sync after). Closing it (Alt+F4 included) only hides it,
/// so that it reopens where it was, at the size the user gave it. It resizes, maximizes and
/// is placed ([`placeable`]) as another program's window. The dock lists it like another program's window
/// ([`settings_handle`]), reads its windows again when it shows, hides or changes screen,
/// and hides while it is maximized in front.
fn create_settings(app: &AppHandle, jump: SettingsJump) -> tauri::Result<()> {
    let url = WebviewUrl::App(
        format!(
            "index.html?view=settings&{}{}",
            settings_query(&jump),
            surface::theme_query(None)
        )
        .into(),
    );
    let (work_width, work_height) = primary_work_size();
    let (width, height) = settings_size(work_width, work_height);
    let (min_width, min_height) = settings_min_size(work_width, work_height);
    let window = WebviewWindowBuilder::new(app, SETTINGS_LABEL, url)
        .title("Réglages de Berth")
        .inner_size(width, height)
        .min_inner_size(min_width, min_height)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(true)
        .maximizable(true)
        .center()
        .focused(true)
        .build()?;
    SETTINGS_HANDLE.store(super::native_handle(&window)?.0, Ordering::Relaxed);
    crate::popup::follow(app, SETTINGS_LABEL, crate::popup::current_surface(app));
    let hidden = window.clone();
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let _ = hidden.hide();
            crate::dock::running::refresh(&handle);
            crate::placement::own_hidden(&handle);
        }
        // The shell's events skip Berth's own windows.
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            if let Some(window) = settings_handle() {
                crate::dock::running::moved(&handle, window);
                crate::placement::own_moved(&handle, window);
            }
        }
        _ => {}
    });
    crate::dock::running::refresh(app);
    Ok(())
}

/// Hides the settings window. Main thread only.
pub fn close_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        let _ = window.hide();
        crate::dock::running::refresh(app);
        crate::placement::own_hidden(app);
    }
}

/// Posts [`open_settings`] to the main thread.
pub fn open_settings_later(app: &AppHandle, jump: Option<SettingsJump>) {
    later(app, "settings window", move |app| open_settings(app, jump));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_window_starts_on_the_requested_page() {
        assert_eq!(
            settings_opening(false, Some(SettingsPage::Widgets.into())),
            SettingsOpening::Create(SettingsJump {
                page: SettingsPage::Widgets,
                highlight: false,
                target: None
            })
        );
    }

    #[test]
    fn a_new_window_without_a_page_starts_on_appearance() {
        assert_eq!(
            settings_opening(false, None),
            SettingsOpening::Create(SettingsJump::default())
        );
        assert_eq!(SettingsJump::default().page, SettingsPage::Appearance);
    }

    #[test]
    fn an_open_window_switches_to_the_requested_page_and_keeps_the_highlight() {
        let jump = SettingsJump {
            page: SettingsPage::Weather,
            highlight: true,
            target: None,
        };
        assert_eq!(
            settings_opening(true, Some(jump)),
            SettingsOpening::Show(Some(SettingsJump {
                page: SettingsPage::Weather,
                highlight: true,
                target: None
            }))
        );
    }

    #[test]
    fn page_names_match_the_strings_the_views_use() {
        for (page, name) in [
            (SettingsPage::TopBar, "topbar"),
            (SettingsPage::Windows, "windows"),
            (SettingsPage::Weather, "weather"),
            (SettingsPage::Aircraft, "aircraft"),
            (SettingsPage::Lol, "lol"),
            (SettingsPage::Mercedes, "mercedes"),
            (SettingsPage::About, "about"),
        ] {
            assert_eq!(page.as_str(), name);
            assert_eq!(serde_json::to_string(&page).unwrap(), format!("\"{name}\""));
            assert_eq!(
                serde_json::from_str::<SettingsPage>(&format!("\"{name}\"")).unwrap(),
                page
            );
        }
    }

    #[test]
    fn an_open_window_without_a_page_keeps_its_page() {
        assert_eq!(settings_opening(true, None), SettingsOpening::Show(None));
    }

    #[test]
    fn a_jump_reaches_the_view_as_page_and_highlight() {
        let jump = SettingsJump {
            page: SettingsPage::Weather,
            highlight: true,
            target: None,
        };
        assert_eq!(
            serde_json::to_string(&jump).unwrap(),
            r#"{"page":"weather","highlight":true}"#
        );
    }

    #[test]
    fn the_address_carries_the_page_and_only_a_wanted_highlight() {
        let lit = SettingsJump {
            page: SettingsPage::Lol,
            highlight: true,
            target: None,
        };
        assert_eq!(settings_query(&lit), "page=lol&highlight=1");
        assert_eq!(
            settings_query(&SettingsPage::Appearance.into()),
            "page=appearance"
        );
    }

    #[test]
    fn a_target_reaches_the_view_as_the_views_write_it() {
        let kind = WidgetKind::parse("countdown").unwrap();
        for (target, json, query) in [
            (
                SettingsTarget::External(kind),
                r#"{"external":"countdown"}"#,
                "page=widgets&external=countdown",
            ),
            (
                SettingsTarget::Install,
                r#""install""#,
                "page=widgets&install=1",
            ),
        ] {
            let jump = SettingsJump {
                target: Some(target.clone()),
                ..SettingsPage::Widgets.into()
            };
            assert_eq!(serde_json::to_string(&target).unwrap(), json);
            assert_eq!(
                serde_json::from_str::<SettingsTarget>(json).unwrap(),
                target
            );
            assert_eq!(settings_query(&jump), query);
            assert!(target.is_valid());
        }
        let forged: SettingsTarget = serde_json::from_str(r#"{"external":"a&b"}"#).unwrap();
        assert!(!forged.is_valid());
    }

    #[test]
    fn the_window_is_the_mockup_size_on_a_large_screen() {
        assert_eq!(settings_size(1920.0, 1032.0), (1200.0, 800.0));
    }

    #[test]
    fn the_window_shrinks_to_a_small_work_area() {
        assert_eq!(settings_size(1093.0, 590.0), (1045.0, 542.0));
    }

    #[test]
    fn the_minimum_is_940_by_560_on_a_large_screen() {
        assert_eq!(settings_min_size(1920.0, 1032.0), (940.0, 560.0));
    }

    #[test]
    fn the_minimum_never_exceeds_the_opening_size() {
        assert_eq!(settings_size(800.0, 500.0), (752.0, 452.0));
        assert_eq!(settings_min_size(800.0, 500.0), (752.0, 452.0));
    }
}
