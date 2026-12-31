//! The settings window: created hidden the first time it is asked for, then shown and
//! hidden. It shows once its view is ready and has painted ([`super::reveal`]); an opening
//! switches its page ([`SettingsJump`]) and may light the page's target card.

mod place;

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicIsize, Ordering};

use berth_core::layout::WidgetKind;
use berth_shell::WindowHandle;
use serde::{Deserialize, Serialize};
use tauri::webview::PageLoadEvent;
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};

use crate::external::program::Programs;
use crate::surface;

use super::reveal::{now_ms, Act, Reveal, READY_TIMEOUT};
use super::{after, later};
use place::{first_placement, settings_min_size, settings_size};

/// Label of the settings window.
pub(crate) const SETTINGS_LABEL: &str = "settings";

thread_local! {
    /// When the window shows. Main thread only.
    static REVEAL: RefCell<Reveal<SettingsJump>> = RefCell::default();
    /// Whether the user has the window. Main thread only.
    static SIGHT: Cell<Sight> = const {
        Cell::new(Sight { hidden: false, minimized: false })
    };
}

/// What keeps the window off the screen. One that is only covered is still there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Sight {
    hidden: bool,
    minimized: bool,
}

impl Sight {
    /// Whether the window is on screen.
    fn shown(self) -> bool {
        !self.hidden && !self.minimized
    }

    /// What the view must be told when the window goes from `self` to `next`: nothing when it
    /// changes nothing for it.
    fn news(self, next: Sight) -> Option<bool> {
        (self.shown() != next.shown()).then_some(next.shown())
    }
}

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

/// Event that tells the view whether its window is on screen, neither hidden nor minimized: it
/// then lets the previews of the installed widgets go, or runs them again. WebView2 is not told
/// that the window around it was hidden, so the page cannot know by itself. A boolean.
const SETTINGS_SHOWN_EVENT: &str = "berth://settings-shown";

/// Event that tells the view that its window was closed, which only hides it: what was typed
/// for a key or an account and not sent must go. Not sent when it is minimized.
const SETTINGS_CLOSED_EVENT: &str = "berth://settings-closed";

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

/// What is meant on the page the settings window goes to; all are on Widgets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SettingsTarget {
    /// The section of this installed widget's settings.
    External(WidgetKind),
    /// The question whether this installed widget may run its program, on its page. Asking is
    /// all it does: only the person's answer there allows anything.
    Allow(WidgetKind),
    /// Installing a widget.
    Install,
}

impl SettingsTarget {
    /// Whether the target may be passed on: a widget's id has the shape of a kind.
    pub fn is_valid(&self) -> bool {
        match self {
            SettingsTarget::External(kind) | SettingsTarget::Allow(kind) => {
                WidgetKind::parse(kind.as_str()).is_some()
            }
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

/// The primary monitor's logical work size, or the mockup size when no monitor is primary.
pub(super) fn primary_work_size() -> (f64, f64) {
    berth_shell::monitors()
        .into_iter()
        .find(|m| m.primary)
        .map(|m| (m.work.2 as f64 / m.dpi_scale, m.work.3 as f64 / m.dpi_scale))
        .unwrap_or((1200.0, 800.0))
}

/// Asks for the settings window on `jump`, or on the page it has: it shows, focused, at once
/// when it already painted that page, else as soon as it has ([`Reveal`]). The first request
/// creates it: kept ready from the start, it would hold its memory for nothing. Main thread
/// only.
pub fn open_settings(app: &AppHandle, jump: Option<SettingsJump>) {
    if !ensure_created(app) {
        return;
    }
    // Before the view hears of it: it says at once whose page it shows.
    if let Some(programs) = app.try_state::<Programs>() {
        programs.settings_window(true);
    }
    let act = REVEAL.with_borrow_mut(|r| r.ask(jump, now_ms()));
    perform(app, act);
    if REVEAL.with_borrow(|r| r.deadline().is_some()) {
        after(app, "settings window", READY_TIMEOUT, |app| {
            let act = REVEAL.with_borrow_mut(|r| r.tick(now_ms()));
            perform(app, act);
        });
    }
}

/// The view has drawn and listens for its pages. Main thread only.
pub(super) fn settings_ready(app: &AppHandle) {
    // Closed while it loaded: the view did not hear of it.
    if !SIGHT.get().shown() {
        tell_shown(app, false);
    }
    let act = REVEAL.with_borrow_mut(Reveal::ready);
    perform(app, act);
}

/// The view has painted for `turn`. Main thread only.
pub(super) fn settings_painted(app: &AppHandle, turn: u32) {
    let act = REVEAL.with_borrow_mut(|r| r.painted(turn));
    perform(app, act);
}

/// Creates the settings window, hidden, unless it exists; `false` when it cannot (logged).
fn ensure_created(app: &AppHandle) -> bool {
    if app.get_webview_window(SETTINGS_LABEL).is_some() {
        return true;
    }
    create_settings(app)
        .map_err(|e| crate::log::line(&format!("settings window: {e}")))
        .is_ok()
}

/// Does what [`Reveal`] decided. The page goes to the view before the window shows.
fn perform(app: &AppHandle, act: Act<SettingsJump>) {
    let Some(window) = app.get_webview_window(SETTINGS_LABEL) else {
        return;
    };
    match act {
        Act::Paint { jump, first, turn } => {
            if first {
                place_first(&window);
            }
            if let Some(jump) = jump {
                send(&window, jump);
            }
            super::show_cloaked(&window, turn);
        }
        Act::Show { first, late } => {
            if let Some(late) = late {
                crate::log::line(&format!("settings window: {}", late.line()));
            }
            if first {
                place_first(&window);
            }
            reveal(app, &window);
        }
        Act::SendAndShow(jump) => {
            send(&window, jump);
            reveal(app, &window);
        }
        Act::Send(jump) => send(&window, jump),
        Act::Nothing => {}
    }
}

/// Shows the window to the user.
fn reveal(app: &AppHandle, window: &WebviewWindow) {
    super::show_focused(window);
    see(app, window, false);
    // Berth's own windows raise no window-list event: the dock lists it now.
    crate::dock::running::refresh(app);
}

/// Sends `jump` to the view, on [`SETTINGS_PAGE_EVENT`].
fn send(window: &WebviewWindow, jump: SettingsJump) {
    if let Err(e) = window.emit_to(SETTINGS_LABEL, SETTINGS_PAGE_EVENT, jump) {
        crate::log::line(&format!("settings window: {e}"));
    }
}

/// Lays the window out for the primary screen as it is now: it may have changed since the
/// window was created. The minimum first, which would hold back a smaller size; then the
/// whole rectangle by [`super::place`], which holds through a change of scale.
fn place_first(window: &WebviewWindow) {
    let Some(screen) = berth_shell::monitors().into_iter().find(|m| m.primary) else {
        return;
    };
    let at = first_placement(screen.work, screen.dpi_scale);
    let min = LogicalSize::new(at.min.0, at.min.1);
    let placed = window
        .set_min_size(Some(min))
        .and_then(|()| super::native_handle(window))
        .map(|handle| super::place(handle, at.rect));
    if let Err(e) = placed {
        crate::log::line(&format!("settings window: {e}"));
    }
}

/// Creates the settings window, hidden, on Appearance: the page asked for is sent once its
/// view listens. It is frameless and transparent: the view draws a card with rounded
/// corners. It is dressed for the « Transparence » slider as the popups are
/// (`popup::follow`, at every sync after). Closing it (Alt+F4 included) only hides it,
/// so that it reopens where it was, at the size the user gave it. It resizes, maximizes and
/// is placed ([`placeable`]) as another program's window. The dock lists it like another
/// program's window ([`settings_handle`]), reads its windows again when it shows, hides or
/// changes screen, and hides while it is maximized in front.
fn create_settings(app: &AppHandle) -> tauri::Result<()> {
    let url = WebviewUrl::App(
        format!(
            "index.html?view=settings&page=appearance{}",
            surface::theme_query(None)
        )
        .into(),
    );
    let (work_width, work_height) = primary_work_size();
    let (width, height) = settings_size(work_width, work_height);
    let (min_width, min_height) = settings_min_size(work_width, work_height);
    let window = WebviewWindowBuilder::new(app, SETTINGS_LABEL, url)
        .general_autofill_enabled(false)
        // Its previews run the views of installed widgets, as the tiles do.
        .initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)
        .title("Réglages de Berth")
        .on_page_load(|window, load| {
            // A view that is reloaded cannot say that it left a widget's page.
            if load.event() == PageLoadEvent::Started {
                no_page(window.app_handle());
            }
        })
        .inner_size(width, height)
        .min_inner_size(min_width, min_height)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(true)
        .maximizable(true)
        .center()
        .focused(false)
        .visible(false)
        .build()?;
    SETTINGS_HANDLE.store(super::native_handle(&window)?.0, Ordering::Relaxed);
    crate::popup::follow(app, SETTINGS_LABEL, crate::popup::current_surface(app));
    let hidden = window.clone();
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(&handle, &hidden);
        }
        // The shell's events skip Berth's own windows.
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            // Minimizing and restoring are resizes.
            see(&handle, &hidden, SIGHT.get().hidden);
            if let Some(window) = settings_handle() {
                crate::dock::running::moved(&handle, window);
                crate::placement::own_moved(&handle, window);
            }
        }
        _ => {}
    });
    Ok(())
}

/// Takes note of where the window is, and tells its view when that changes something for it.
/// Main thread only.
fn see(app: &AppHandle, window: &WebviewWindow, hidden: bool) {
    let minimized = super::native_handle(window).is_ok_and(berth_shell::is_minimized);
    let next = Sight { hidden, minimized };
    if let Some(shown) = SIGHT.replace(next).news(next) {
        tell_shown(app, shown);
    }
}

fn tell_shown(app: &AppHandle, shown: bool) {
    if let Err(e) = app.emit_to(SETTINGS_LABEL, SETTINGS_SHOWN_EVENT, shown) {
        crate::log::line(&format!("settings window: {e}"));
    }
}

/// Hides the settings window. Main thread only.
pub fn close_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        hide(app, &window);
    }
}

/// Hides `window`, the settings window, cloaked or not, and drops the request under way: it
/// would open again by itself.
fn hide(app: &AppHandle, window: &WebviewWindow) {
    REVEAL.with_borrow_mut(Reveal::hidden);
    super::conceal(window);
    // A hidden page needs no program; the view says it again when it shows.
    if let Some(programs) = app.try_state::<Programs>() {
        programs.settings_window(false);
    }
    see(app, window, true);
    if let Err(e) = app.emit_to(SETTINGS_LABEL, SETTINGS_CLOSED_EVENT, ()) {
        crate::log::line(&format!("settings window: {e}"));
    }
    crate::dock::running::refresh(app);
    crate::placement::own_hidden(app);
}

fn no_page(app: &AppHandle) {
    if let Some(programs) = app.try_state::<Programs>() {
        programs.set_page(None);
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
    fn the_view_hears_only_when_its_window_leaves_the_screen_or_comes_back() {
        let sight = |hidden, minimized| Sight { hidden, minimized };
        let on_screen = Sight::default();
        assert_eq!(on_screen.news(sight(true, false)), Some(false));
        assert_eq!(on_screen.news(sight(false, true)), Some(false));
        assert_eq!(on_screen.news(on_screen), None);
        // Closed while minimized, then asked for again.
        assert_eq!(sight(false, true).news(sight(true, true)), None);
        assert_eq!(sight(true, true).news(sight(true, false)), None);
        assert_eq!(sight(true, false).news(on_screen), Some(true));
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
            assert_eq!(serde_json::to_string(&page).unwrap(), format!("\"{name}\""));
            assert_eq!(
                serde_json::from_str::<SettingsPage>(&format!("\"{name}\"")).unwrap(),
                page
            );
        }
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
    fn a_target_reaches_the_view_as_the_views_write_it() {
        let kind = WidgetKind::parse("countdown").unwrap();
        for (target, json) in [
            (
                SettingsTarget::External(kind.clone()),
                r#"{"external":"countdown"}"#,
            ),
            (SettingsTarget::Allow(kind), r#"{"allow":"countdown"}"#),
            (SettingsTarget::Install, r#""install""#),
        ] {
            assert_eq!(serde_json::to_string(&target).unwrap(), json);
            assert_eq!(
                serde_json::from_str::<SettingsTarget>(json).unwrap(),
                target
            );
            assert!(target.is_valid());
        }
        for json in [r#"{"external":"a&b"}"#, r#"{"allow":"a&b"}"#] {
            let forged: SettingsTarget = serde_json::from_str(json).unwrap();
            assert!(!forged.is_valid(), "{json}");
        }
    }
}
