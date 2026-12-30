//! Carrying out an opening of the preview panel: lists the windows off the main thread,
//! registers their DWM thumbnails, sends the content to the view, places and shows the
//! window once the view has drawn it ([`ready`]), and has it leave ([`close`]).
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
use super::motion::{card_picture_delay, draw, draw_later};
use super::session::enters;
use super::{dismiss, later, peek, window, Shown, Target, PREVIEW};
use crate::app::{monitor_info, Shared};
use crate::dock;
use crate::dock::running::{self, ListedWindow};
use crate::{log, popup, windows};

/// Event that gives the open preview window its content, a [`PreviewContent`].
const PREVIEW_EVENT: &str = "berth://preview";

/// What the view was last sent.
pub(super) struct Panel {
    pub(super) content: PreviewContent,
    /// The windows of the content, in its order.
    handles: Vec<WindowHandle>,
    /// The picture of each window DWM has one for, by the window's id. Shared so that
    /// [`ready`] draws them without borrowing the state.
    pub(super) pictures: Rc<Vec<(u32, Thumbnail)>>,
}

/// What a new reading of the windows changes in the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    /// Nothing.
    Nothing,
    /// Only which window is in front: the cards and their pictures stay.
    Front,
    /// The windows, their order or their titles.
    Windows,
}

/// Compares the windows `shown`, whose handles are `handles`, with those `listed` now.
fn change(handles: &[WindowHandle], shown: &[PreviewWindow], listed: &[ListedWindow]) -> Change {
    let before = handles.iter().zip(shown).map(|(h, w)| (*h, &w.title));
    if !before.eq(listed.iter().map(|w| (w.window, &w.title))) {
        return Change::Windows;
    }
    let front = shown.iter().map(|w| w.current);
    if front.eq(listed.iter().map(|w| w.current)) {
        Change::Nothing
    } else {
        Change::Front
    }
}

/// Starts an opening for the hovered app `key`. A panel already shown for another app stays
/// as it is until the view has drawn this one.
pub(super) fn open(app: &AppHandle, key: &AppKey) {
    let target = PREVIEW.with_borrow_mut(|p| {
        p.target = p.hovered.clone().filter(|t| &t.key == key);
        if p.target.is_some() {
            p.sessions.open(key);
        }
        if let Some(shown) = &mut p.shown {
            shown.held = None;
        }
        p.next_opening();
        p.listings.give_up();
        p.target.clone()
    });
    if let Some(target) = target {
        list(app, target);
    } else {
        dismiss(app);
    }
}

/// Lists the windows the dock of `target`, the current opening's, acts on for its app, on a
/// blocking task: their titles come from other applications.
pub(super) fn list(app: &AppHandle, target: Target) {
    let number = PREVIEW.with_borrow_mut(|p| p.listings.ask());
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let windows = running::preview_windows(&app, &target.key, Some(&target.monitor));
        later(&app, move |app| listed(app, number, windows));
    });
}

/// Takes the `windows` of listing `number`: drops them when the panel closed or moved to
/// another app since, or when a listing asked later was already taken; closes without a
/// window, and else sends the view a content, under a new opening number when the current
/// one already has a content and the windows changed since. When only the window in
/// front changed, the same content goes again with its mark moved: same number, ids and
/// pictures, so nothing flickers and the panel is not placed again.
fn listed(app: &AppHandle, number: u64, windows: Vec<ListedWindow>) {
    let mut marked = None;
    let current = PREVIEW.with_borrow_mut(|p| {
        if !p.listings.take(number) {
            return None;
        }
        let target = p.target.clone()?;
        let opening = p.opening;
        let sent = p.panel.as_mut().filter(|x| x.content.opening == opening);
        let Some(panel) = sent else {
            return Some((target, opening));
        };
        match change(&panel.handles, &panel.content.windows, &windows) {
            Change::Nothing => None,
            Change::Front => {
                for (shown, listed) in panel.content.windows.iter_mut().zip(&windows) {
                    shown.current = listed.current;
                }
                marked = Some(panel.content.clone());
                None
            }
            Change::Windows => Some((target, p.next_opening())),
        }
    });
    if let Some(content) = marked {
        emit(app, content);
    }
    let Some((target, opening)) = current else {
        return;
    };
    let handles: Vec<WindowHandle> = windows.iter().map(|w| w.window).collect();
    peek::listed(app, &handles);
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
        session: PREVIEW.with_borrow(|p| p.sessions.current()),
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
    emit(app, content);
    true
}

/// Gives the view its `content`.
fn emit(app: &AppHandle, content: PreviewContent) {
    if let Err(e) = app.emit_to(window::LABEL, PREVIEW_EVENT, content) {
        log::line(&format!("preview: {e}"));
    }
}

/// The view has drawn `opening`, on a card of size `card` with a place for each picture:
/// places the window above the icon, shows it, without giving it the focus, and tells the
/// view to enter, unless it shows a refreshed content of the same hover ([`super::session`]);
/// each picture is drawn once its card has landed, at once for a refreshed content
/// ([`card_picture_delay`]). An answer for an older opening is dropped. Main thread only.
///
/// Reads the motion level, which takes the core's lock.
pub fn ready(app: &AppHandle, opening: u32, card: PanelSize, shots: &[Shot]) {
    let drawn = PREVIEW.with_borrow(|p| {
        let panel = p.panel.as_ref()?;
        let current = answers(p.opening, opening) && panel.content.opening == opening;
        let order: Vec<u32> = panel.content.windows.iter().map(|w| w.id).collect();
        let session = panel.content.session;
        let entering = enters(p.shown.as_ref().map(|s| s.session), session);
        current.then_some((
            p.window?,
            p.target.clone()?,
            Rc::clone(&panel.pictures),
            order,
            (session, entering),
        ))
    });
    let Some((window, target, pictures, order, (session, entering))) = drawn else {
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
        crate::popup::glass_on(super::LABEL),
    );
    let Rect { x, y, w, h } = at.window;
    windows::place(window, (x, y, w, h));
    let level = crate::motion::level(app);
    for (id, _) in pictures.iter() {
        let shot = shots.iter().find(|shot| shot.id == *id);
        let Some(rect) = shot.and_then(|&shot| shot_to_physical(shot, monitor.dpi_scale)) else {
            continue;
        };
        // The card's place in the content, as the view's cascade counts it.
        let index = order.iter().position(|o| o == id).unwrap_or(0);
        match card_picture_delay(index, level, entering) {
            0 => draw(&pictures, *id, rect),
            delay => draw_later(app, opening, *id, rect, delay),
        }
    }
    let opens = PREVIEW.with_borrow_mut(|p| {
        let before = p.shown.take();
        let opens = before.is_none();
        // A card still held goes on counting: the pointer is on it, not on the last one.
        let held = before
            .filter(|before| before.key == target.key)
            .map(|before| before.held.unwrap_or(before.card));
        p.shown = Some(Shown {
            key: target.key,
            session,
            card: at.panel,
            held,
        });
        opens
    });
    peek::open();
    if opens {
        berth_shell::set_layer(&[window], true);
        berth_shell::show(window);
        dock::preview_open(app, true);
    }
    let anchor = (target.center_x, at.window.y + at.window.h);
    // Keyed by the hover, not the opening: a refreshed content does not enter again.
    popup::shown(app, super::LABEL, Some(session), anchor, (x, y, w, h));
    // The card may have come, or shrunk, under a still cursor.
    dock::check_cursor(app);
}

/// Has the panel leave ([`popup::leave`]), its pictures dropped at once, and forgets what
/// it showed.
pub(super) fn close(app: &AppHandle) {
    peek::close(app);
    let (window, panel) = PREVIEW.with_borrow_mut(|p| {
        p.target = None;
        p.next_opening();
        p.sessions.close();
        p.listings.give_up();
        let shown = p.shown.take().is_some();
        (p.window.filter(|_| shown), p.panel.take())
    });
    // Before the window leaves: DWM draws them outside the view's exit.
    drop(panel);
    if window.is_some() {
        popup::leave(app, super::LABEL);
        dock::preview_open(app, false);
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Two windows, the first in front.
    fn listed() -> Vec<ListedWindow> {
        let window = |handle, title: &str, current| ListedWindow {
            window: WindowHandle(handle),
            title: title.into(),
            current,
        };
        vec![window(1, "Inbox", true), window(2, "Page", false)]
    }

    /// What `windows` change in a panel that shows [`listed`].
    fn change_to(windows: &[ListedWindow]) -> Change {
        let shown: Vec<PreviewWindow> = listed()
            .into_iter()
            .zip(7..)
            .map(|(w, id)| PreviewWindow {
                id,
                title: w.title,
                current: w.current,
                source: None,
            })
            .collect();
        change(&[WindowHandle(1), WindowHandle(2)], &shown, windows)
    }

    #[test]
    fn the_same_windows_change_nothing() {
        assert_eq!(change_to(&listed()), Change::Nothing);
    }

    #[test]
    fn another_window_in_front_changes_only_the_mark() {
        let mut windows = listed();
        windows[0].current = false;
        // No window of the app in front: a Berth window, or another application's.
        assert_eq!(change_to(&windows), Change::Front);
        windows[1].current = true;
        assert_eq!(change_to(&windows), Change::Front);
    }

    #[test]
    fn other_windows_or_titles_change_the_panel() {
        let mut retitled = listed();
        retitled[1].title = "Other page".into();
        assert_eq!(change_to(&retitled), Change::Windows);
        assert_eq!(change_to(&listed()[..1]), Change::Windows);
        let mut opened = listed();
        opened.push(ListedWindow {
            window: WindowHandle(3),
            ..opened[1].clone()
        });
        assert_eq!(change_to(&opened), Change::Windows);
        // Replaced by another window under the same title, whatever is in front.
        let mut replaced = listed();
        replaced[1].window = WindowHandle(9);
        assert_eq!(change_to(&replaced), Change::Windows);
        replaced[0].current = false;
        assert_eq!(change_to(&replaced), Change::Windows);
    }
}
