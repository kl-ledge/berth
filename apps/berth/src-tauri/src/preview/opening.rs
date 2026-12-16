//! Carrying out an opening of the preview panel: lists the windows off the main thread,
//! registers their DWM thumbnails, sends the content to the view, places and shows the
//! window once the view has drawn it ([`ready`]), and hides it.
//!
//! When the panel opens and closes is [`super`]'s job, which owns the state. Main thread
//! only, but for the listing; the state is never borrowed across a call on a window.

use std::rc::Rc;

use berth_core::dock::{preview_layout, preview_max_height, preview_place, AppKey};
use berth_core::layout::{MonitorId, MonitorInfo, Rect};
use berth_shell::{Thumbnail, WindowHandle};
use tauri::{AppHandle, Emitter, Manager};

use super::content::{
    answers, keeps_open, shot_to_physical, PanelSize, PreviewContent, PreviewWindow, Shot,
    SourceSize,
};
use super::{dismiss, later, window, Target, PREVIEW};
use crate::app::{monitor_info, Shared};
use crate::dock;
use crate::dock::running::{self, ListedWindow};
use crate::{log, windows};

/// Event that gives the open preview window its content, a [`PreviewContent`].
const PREVIEW_EVENT: &str = "berth://preview";

/// What the view was last sent.
pub(super) struct Panel {
    pub(super) content: PreviewContent,
    /// The windows of the content, in its order.
    handles: Vec<WindowHandle>,
    /// The picture of each window DWM has one for, by the window's id. Shared so that
    /// [`ready`] draws them without borrowing the state.
    pictures: Rc<Vec<(u32, Thumbnail)>>,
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

/// Starts an opening for the hovered app `key`. A panel already shown for another app stays
/// as it is until the view has drawn this one.
pub(super) fn open(app: &AppHandle, key: &AppKey) {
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
pub(super) fn list(app: &AppHandle, key: AppKey, opening: u32) {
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
pub(super) fn close(app: &AppHandle) {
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
