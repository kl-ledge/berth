//! The dock's window previews: one reusable `preview` window, opened above the icon of an
//! app with at least two windows, with a live picture of each (ADR 0016).
//!
//! `berth_core::dock::PreviewTracker` decides when the panel opens and closes; this module
//! feeds it the dock's hovers ([`hover`]), the cursor watch ([`cursor`]) and the time
//! ([`tick`]), and carries out its steps. An opening lists the windows off the main thread,
//! registers their DWM thumbnails, and sends the content to the view, which draws the cards
//! and answers with their size ([`ready`]): only then is the window placed and shown, so it
//! never flashes what it held before. Each opening has a number, and an answer for an older
//! one is dropped ([`content`]). It never reads, keeps or logs a title or a pixel beyond
//! what the view draws.
//!
//! The state lives in a thread-local that only the main thread reaches, like the docks: it
//! owns the window and the thumbnails. It is never borrowed across a call on a window,
//! which may deliver messages, nor while the docks or the locks are held.

pub mod content;
mod window;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use berth_core::dock::{
    preview_layout, preview_max_height, preview_place, AppKey, PreviewStep, PreviewTracker,
};
use berth_core::layout::{MonitorId, MonitorInfo, Rect};
use berth_shell::{Thumbnail, WindowHandle};
use tauri::{AppHandle, Emitter, Manager};

use crate::app::{monitor_info, Shared};
use crate::dock::running::{self, ListedWindow};
use crate::dock::{self, cursor_on_shell};
use crate::{log, windows};
use content::{
    answers, keeps_open, shot_to_physical, PanelSize, PreviewContent, PreviewWindow, Shot,
    SourceSize,
};

/// Event that gives the open preview window its content, a [`PreviewContent`].
const PREVIEW_EVENT: &str = "berth://preview";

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

/// What the view was last sent.
struct Panel {
    content: PreviewContent,
    /// The windows of the content, in its order.
    handles: Vec<WindowHandle>,
    /// The picture of each window DWM has one for, by the window's id. Shared so that
    /// [`ready`] draws them without borrowing the state.
    pictures: Rc<Vec<(u32, Thumbnail)>>,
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
    /// The window, once created.
    window: Option<WindowHandle>,
    /// `None` until the view is sent a content. While the panel moves to another app it
    /// stays that of the app before, with an older number.
    panel: Option<Panel>,
    /// The card on the screen; `None` while the window is hidden.
    shown: Option<Rect>,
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

impl Panel {
    /// Whether it already shows `windows`: the same ones, under the same titles.
    fn lists(&self, windows: &[ListedWindow]) -> bool {
        self.handles
            .iter()
            .zip(&self.content.windows)
            .map(|(handle, shown)| (*handle, &shown.title))
            .eq(windows.iter().map(|w| (w.window, &w.title)))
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
    let counted = target
        .as_ref()
        .map(|t| (t.key.clone(), running::window_count(app, &t.key)));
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

/// The panel's card on the screen of `monitor`, while it is shown there.
pub fn shown_on(monitor: &MonitorId) -> Option<Rect> {
    PREVIEW.with_borrow(|p| {
        p.shown
            .filter(|_| p.target.as_ref().is_some_and(|t| &t.monitor == monitor))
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
        let on_panel = cursor_on_shell(at, p.shown);
        let step = p.tracker.cursor(p.now(), on_shell, on_panel);
        Some((step, p.window.filter(|_| p.shown.is_some()), on_panel))
    });
    let Some((step, window, on_panel)) = read else {
        return;
    };
    if let Some(window) = window {
        berth_shell::set_click_through(window, !on_panel);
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
    }
}

/// Reads the open panel's windows again after the taskbar's changed; does nothing while it
/// is closed. Called from the dock's worker.
pub fn relist_later(app: &AppHandle) {
    later(app, |app| {
        let open = PREVIEW.with_borrow(|p| Some((p.target.as_ref()?.key.clone(), p.opening)));
        if let Some((key, opening)) = open {
            list(app, key, opening);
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

/// Starts an opening for the hovered app `key`. A panel already shown for another app stays
/// as it is until the view has drawn this one.
fn open(app: &AppHandle, key: &AppKey) {
    let opening = PREVIEW.with_borrow_mut(|p| {
        p.target = p.hovered.clone().filter(|t| &t.key == key);
        p.target.is_some().then(|| p.next_opening())
    });
    match opening {
        Some(opening) => list(app, key.clone(), opening),
        None => dismiss(app),
    }
}

/// Lists the windows of `key` for `opening` on a blocking task: their titles come from
/// other applications.
fn list(app: &AppHandle, key: AppKey, opening: u32) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let windows = running::preview_windows(&app, &key);
        later(&app, move |app| listed(app, opening, windows));
    });
}

/// Takes the `windows` listed for `opening`: drops them when it is no longer the current
/// one, closes under two windows, and else sends the view a content, under a new number
/// when the opening already has one and the windows changed since.
fn listed(app: &AppHandle, opening: u32, windows: Vec<ListedWindow>) {
    let current = PREVIEW.with_borrow_mut(|p| {
        if !answers(p.opening, opening) {
            return None;
        }
        let target = p.target.clone()?;
        match &p.panel {
            Some(panel) if panel.content.opening == opening => {
                if panel.lists(&windows) {
                    return None;
                }
                Some((target, p.next_opening()))
            }
            _ => Some((target, opening)),
        }
    });
    let Some((target, opening)) = current else {
        return;
    };
    if !keeps_open(windows.len()) || !send(app, &target, opening, windows) {
        dismiss(app);
    }
}

/// Registers a picture of each window and sends the view the content of `opening`; false
/// when the screen is gone or the window cannot be created.
fn send(app: &AppHandle, target: &Target, opening: u32, windows: Vec<ListedWindow>) -> bool {
    let Some((monitor, dock_pct)) = screen(app, &target.monitor) else {
        return false;
    };
    let window = match window(app) {
        Ok(window) => window,
        Err(e) => {
            log::line(&format!("preview: {e}"));
            return false;
        }
    };
    // Before the view hears of the new cards: an old picture must not sit on one of them.
    let old = PREVIEW.with_borrow_mut(|p| p.panel.take());
    drop(old);
    let handles: Vec<WindowHandle> = windows.iter().map(|w| w.window).collect();
    let ids = running::number_preview(app, &handles);
    let mut pictures = Vec::new();
    let items = ids
        .into_iter()
        .zip(windows)
        .map(|(id, listed)| {
            let picture = Thumbnail::register(window, listed.window)
                .map_err(|e| log::line(&format!("preview: no picture: {e}")))
                .ok();
            let source = picture.as_ref().and_then(Thumbnail::source_size);
            pictures.extend(picture.filter(|_| source.is_some()).map(|p| (id, p)));
            PreviewWindow {
                id,
                title: listed.title,
                current: listed.current,
                source: source.map(|(width, height)| SourceSize { width, height }),
            }
        })
        .collect();
    let (name, icon_id) = running::identity(app, &target.key).unwrap_or_default();
    let content = PreviewContent {
        opening,
        name,
        icon_id,
        // Negative on a screen too low for a panel.
        max_height: preview_max_height(&monitor, dock_pct).max(0.0),
        layout: preview_layout(handles.len(), &monitor),
        windows: items,
    };
    PREVIEW.with_borrow_mut(|p| {
        p.panel = Some(Panel {
            content: content.clone(),
            handles,
            pictures: Rc::new(pictures),
        });
    });
    if let Err(e) = app.emit_to(window::LABEL, PREVIEW_EVENT, content) {
        log::line(&format!("preview: {e}"));
    }
    true
}

/// The view has drawn `opening`, on a card of size `card` with a place for each picture:
/// places the window above the icon, draws the pictures and shows it, without giving it the
/// focus. An answer for an older opening is dropped. Main thread only.
pub fn ready(app: &AppHandle, opening: u32, card: PanelSize, shots: &[Shot]) {
    let drawn = PREVIEW.with_borrow(|p| {
        let panel = p.panel.as_ref()?;
        let current = answers(p.opening, opening) && panel.content.opening == opening;
        current.then_some((p.window?, p.target.clone()?, Rc::clone(&panel.pictures)))
    });
    let Some((window, target, pictures)) = drawn else {
        return;
    };
    let Some((monitor, dock_pct)) = screen(app, &target.monitor) else {
        dismiss(app);
        return;
    };
    let at = preview_place(
        target.center_x,
        (card.width, card.height),
        &monitor,
        dock_pct,
    );
    let Rect { x, y, w, h } = at.window;
    windows::place(window, (x, y, w, h));
    for (id, picture) in pictures.iter() {
        let shot = shots.iter().find(|shot| shot.id == *id);
        let rect = shot.and_then(|&shot| shot_to_physical(shot, monitor.dpi_scale));
        if let Some(Err(e)) = rect.map(|rect| picture.show(rect)) {
            log::line(&format!("preview: picture not drawn: {e}"));
        }
    }
    let opens = PREVIEW.with_borrow_mut(|p| p.shown.replace(at.panel).is_none());
    if opens {
        berth_shell::set_layer(&[window], true);
        berth_shell::show(window);
        dock::preview_open(app, true);
    }
    // The card may have come, or shrunk, under a still cursor.
    dock::check_cursor(app);
}

/// Hides the panel and forgets what it showed.
fn close(app: &AppHandle) {
    let (window, panel) = PREVIEW.with_borrow_mut(|p| {
        p.target = None;
        p.next_opening();
        let shown = p.shown.take().is_some();
        (p.window.filter(|_| shown), p.panel.take())
    });
    if let Some(window) = window {
        berth_shell::hide(window);
        dock::preview_open(app, false);
    }
    drop(panel);
    dock::check_cursor(app);
}

/// The preview window, created on the first opening.
fn window(app: &AppHandle) -> tauri::Result<WindowHandle> {
    if let Some(window) = PREVIEW.with_borrow(|p| p.window) {
        return Ok(window);
    }
    let window = window::create(app)?;
    PREVIEW.with_borrow_mut(|p| p.window = Some(window));
    Ok(window)
}

/// The monitor `id` as it is now and the dock's scale in percent; `None` once it is gone.
fn screen(app: &AppHandle, id: &MonitorId) -> Option<(MonitorInfo, u16)> {
    let monitor = berth_shell::monitors()
        .iter()
        .map(monitor_info)
        .find(|m| &m.id == id)?;
    let dock_pct = app.state::<Shared>().lock().settings().dock_pct;
    Some((monitor, dock_pct))
}
