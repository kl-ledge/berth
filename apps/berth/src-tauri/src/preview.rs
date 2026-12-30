//! The dock's window previews: one reusable `preview` window, opened above the icon of an
//! app with a window, with a live picture of each (ADR 0016), and the window of the card
//! under the pointer at its real size ([`peek`]).
//!
//! `berth_core::dock::PreviewTracker` decides when the panel opens and closes; this module
//! feeds it the dock's hovers ([`hover`]), the cursor watch ([`cursor`]) and the time
//! ([`tick`]), and has its steps carried out ([`opening`]). An opening lists the windows off
//! the main thread, registers their DWM thumbnails, and sends the content to the view, which
//! draws the cards and answers with their size ([`ready`]): only then is the window placed
//! and shown, so it never flashes what it held before. Each opening has a number, and an
//! answer for an older one is dropped ([`content`]); each reading of the windows has one
//! too, so that they count in the order they were asked ([`listings`]). It never reads, keeps or logs a title
//! or a pixel beyond what the view draws.
//!
//! The state lives in a thread-local that only the main thread reaches, like the docks: it
//! owns the window and the thumbnails. It is never borrowed across a call on a window,
//! which may deliver messages, nor while the docks or the locks are held.

pub mod content;
mod listings;
mod motion;
mod opening;
pub mod peek;
mod session;
mod window;

use std::cell::RefCell;
use std::time::{Duration, Instant};

use berth_core::dock::{AppKey, PreviewStep, PreviewTracker};
use berth_core::layout::{MonitorId, Rect};
use berth_shell::WindowHandle;
use tauri::{AppHandle, Manager};

use crate::dock::{cursor_on_shell, running};
use crate::windows;
use content::{on_panel, reach, PreviewContent};
use listings::Listings;
pub use opening::ready;
use opening::{close, list, open, Panel};
use session::Sessions;
pub use window::LABEL;

thread_local! {
    /// The panel; main thread only (see the module docs).
    static PREVIEW: RefCell<Preview> = RefCell::new(Preview::new());
}

/// The app a panel is for, and the icon it stands above.
#[derive(Debug, Clone)]
pub struct Target {
    /// The app.
    pub key: AppKey,
    /// The monitor of its dock.
    pub monitor: MonitorId,
    /// The icon's centre, in physical pixels on the screen.
    pub center_x: i32,
}

/// The card on the screen.
struct Shown {
    /// The app it shows.
    key: AppKey,
    /// The hover it shows ([`session`]).
    session: u32,
    card: Rect,
    /// The card it replaced for the same app, while the pointer stays on it
    /// ([`content::on_panel`]).
    held: Option<Rect>,
}

struct Preview {
    /// Start of the clock the tracker reads.
    origin: Instant,
    tracker: PreviewTracker,
    /// The deadline a timer already waits for.
    armed: Option<u64>,
    /// The icon under the pointer.
    hovered: Option<Target>,
    /// What the open panel is for; `None` while closed.
    target: Option<Target>,
    /// Number of the current opening; a close also takes one, so that nothing still on its
    /// way for the last opening matches.
    opening: u32,
    /// The readings of its windows.
    listings: Listings,
    /// The hovers: a new one per app and after each close ([`session`]).
    sessions: Sessions,
    /// The window, once created.
    window: Option<WindowHandle>,
    /// `None` until the view is sent a content. While the panel moves to another app it
    /// stays that of the app before, with an older number.
    panel: Option<Panel>,
    /// `None` while the window is hidden.
    shown: Option<Shown>,
}

impl Preview {
    fn new() -> Preview {
        Preview {
            origin: Instant::now(),
            tracker: PreviewTracker::default(),
            armed: None,
            hovered: None,
            target: None,
            opening: 0,
            listings: Listings::default(),
            sessions: Sessions::default(),
            window: None,
            panel: None,
            shown: None,
        }
    }

    fn now(&self) -> u64 {
        u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn next_opening(&mut self) -> u32 {
        self.opening = self.opening.wrapping_add(1);
        self.opening
    }
}

/// The app under the pointer on the dock of monitor `from`, `None` between two icons or off
/// its shell. Main thread only.
///
/// A panel never jumps to another screen: it closes there and opens here after the usual
/// wait. A dock the pointer already left says nothing about another dock's icon.
pub fn hover(app: &AppHandle, from: &MonitorId, target: Option<Target>) {
    let (stale, elsewhere) = PREVIEW.with_borrow(|p| {
        let other = |t: &Option<Target>| t.as_ref().is_some_and(|t| &t.monitor != from);
        (
            target.is_none() && other(&p.hovered),
            target.is_some() && other(&p.target),
        )
    });
    if stale {
        return;
    }
    if elsewhere {
        dismiss(app);
    }
    let counted = target.as_ref().map(|t| {
        let count = running::window_count(app, &t.key, Some(&t.monitor));
        (t.key.clone(), count)
    });
    let step = PREVIEW.with_borrow_mut(|p| {
        p.hovered = target;
        p.tracker.icon(p.now(), counted)
    });
    run(app, step);
}

/// The monitor of the icon under the pointer, whose shell [`cursor`] is told about.
pub fn hovered_on() -> Option<MonitorId> {
    PREVIEW.with_borrow(|p| p.hovered.as_ref().map(|t| t.monitor.clone()))
}

/// The panel's card on the screen of `monitor`, while it is shown there, as far up as the
/// pointer may be on it ([`content::reach`]).
pub fn shown_on(monitor: &MonitorId) -> Option<Rect> {
    PREVIEW.with_borrow(|p| {
        let there = p.target.as_ref().is_some_and(|t| &t.monitor == monitor);
        let shown = p.shown.as_ref().filter(|_| there)?;
        Some(reach(shown.card, shown.held))
    })
}

/// Where the watch read the cursor: `at`, on the hovered dock's shell or not. Clicks pass
/// through the window off its card, whose shadow needs a margin. Does nothing while no
/// panel is open or about to be. Main thread only.
pub fn cursor(app: &AppHandle, at: (i32, i32), on_shell: bool) {
    let read = PREVIEW.with_borrow_mut(|p| {
        if p.tracker.deadline().is_none() && p.tracker.open_key().is_none() {
            return None;
        }
        if !on_shell {
            p.hovered = None;
        }
        let on_panel = p.shown.as_mut().is_some_and(|shown| {
            let (on_panel, held) = on_panel(at, shown.card, shown.held);
            shown.held = held;
            on_panel
        });
        let step = p.tracker.cursor(p.now(), on_shell, on_panel);
        let shown = p.window.zip(p.shown.as_ref().map(|s| s.card));
        // Narrower than `on_panel`: a card gone from under the pointer shows nothing.
        let on_card = shown.is_some_and(|(_, card)| cursor_on_shell(at, Some(card)));
        Some((step, shown, on_card))
    });
    let Some((step, shown, on_card)) = read else {
        return;
    };
    if let Some((window, card)) = shown {
        berth_shell::set_click_through(window, !cursor_on_shell(at, Some(card)));
    }
    if !on_card {
        peek::hover(app, None);
    }
    run(app, step);
}

/// Closes the panel at once, or gives up the one about to open. Main thread only.
pub fn dismiss(app: &AppHandle) {
    let step = PREVIEW.with_borrow_mut(|p| {
        p.hovered = None;
        p.tracker.dismiss()
    });
    run(app, step);
}

/// Dismisses a panel open, or about to open, on the screen of `monitor`. Main thread only.
pub fn dismiss_on(app: &AppHandle, monitor: &MonitorId) {
    let there = PREVIEW.with_borrow(|p| {
        [&p.target, &p.hovered]
            .into_iter()
            .flatten()
            .any(|t| &t.monitor == monitor)
    });
    if there {
        dismiss(app);
    }
}

/// While a dock menu is open (`on`), closes the panel and opens none. Main thread only.
pub fn block(app: &AppHandle, on: bool) {
    let step = PREVIEW.with_borrow_mut(|p| p.tracker.block(on));
    run(app, step);
}

/// Dismisses the panel and destroys its window, at the docks' closing. Main thread only.
pub fn destroy(app: &AppHandle) {
    dismiss(app);
    let window = PREVIEW.with_borrow_mut(|p| p.window.take());
    if window.is_some() {
        if let Some(window) = app.get_webview_window(window::LABEL) {
            let _ = window.destroy();
        }
        crate::popup::forget(window::LABEL);
    }
}

/// Reads the open panel's windows again after the taskbar's changed; does nothing while it
/// is closed. Called from the dock's worker.
pub fn relist_later(app: &AppHandle) {
    later(app, |app| {
        let open = PREVIEW.with_borrow(|p| p.target.clone());
        if let Some(target) = open {
            list(app, target);
        }
    });
}

/// What the view was last sent, for its first paint. Main thread only.
pub fn current() -> Option<PreviewContent> {
    PREVIEW.with_borrow(|p| p.panel.as_ref().map(|panel| panel.content.clone()))
}

/// Posts `f` to the main thread.
pub fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    windows::later(app, "preview", f);
}

/// Carries out the tracker's `step`, then waits for its next deadline.
///
/// A hover still on its way when a press dismissed the panel would open it again during a
/// drag: nothing opens while the primary button is down.
fn run(app: &AppHandle, step: PreviewStep) {
    match step {
        PreviewStep::Keep => {}
        PreviewStep::Open(_) if berth_shell::primary_button_down() => dismiss(app),
        PreviewStep::Open(key) => open(app, &key),
        PreviewStep::Close => close(app),
    }
    arm(app);
}

/// Starts a timer for the tracker's deadline unless one already waits for it. A timer whose
/// deadline moved still ticks, which changes nothing.
fn arm(app: &AppHandle) {
    let wait = PREVIEW.with_borrow_mut(|p| {
        let due = p.tracker.deadline();
        if due == p.armed {
            return None;
        }
        p.armed = due;
        due.map(|due| (due, Duration::from_millis(due.saturating_sub(p.now()))))
    });
    if let Some((due, wait)) = wait {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(wait).await;
            later(&app, move |app| tick(app, due));
        });
    }
}

/// The timer set for `due` went off.
fn tick(app: &AppHandle, due: u64) {
    let step = PREVIEW.with_borrow_mut(|p| {
        if p.armed == Some(due) {
            p.armed = None;
        }
        p.tracker.tick(p.now())
    });
    run(app, step);
}
