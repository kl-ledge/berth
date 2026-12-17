//! The bubble under the top bar's status pictograms: one reusable `status-tip` window,
//! opened under the sound, network or battery pictogram the pointer rests on, that says its
//! value (spec 2026-12-17, status hover).
//!
//! `berth_core::bar::StatusTipTracker` decides when the bubble opens, moves and closes;
//! this module feeds it the bars' hovers and presses ([`hover`], [`dismiss_from`]), the
//! bar's panel window ([`block`]), the bars that close or hide ([`fold`]) and the time
//! (`tick`), and carries out its steps. An opening sends the view which pictogram to show
//! ([`STATUS_TIP_EVENT`]); the view draws it from the snapshot and answers with its card's
//! size ([`ready`]): only then is the window placed under the pictogram and shown, without
//! activation. Each opening has a number, and an answer for an older one is dropped; a
//! close takes one too. While the bubble shows the network, the core is told to want the
//! network source (`Core::set_network_watch`), so that it measures the rates even with no
//! Network widget.
//!
//! The state lives in a thread-local that only the main thread reaches, like the
//! preview's. It is never borrowed across a call on a window, which may deliver messages,
//! nor while the core's lock is held.

mod window;

use std::cell::RefCell;
use std::time::{Duration, Instant};

use berth_core::bar::{status_tip_place, StatusItem, StatusTipTracker, TipStep};
use berth_core::dock::preview_window_margin;
use berth_core::layout::{MonitorId, Rect};
use berth_shell::WindowHandle;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::app::{monitor_info, Shared};
use crate::dock::ReportStamp;
use crate::preview::content::PanelSize;
use crate::{bar, log, popup, windows};
pub use window::LABEL;

/// Event that gives the bubble's window its content, a [`StatusTipContent`].
pub const STATUS_TIP_EVENT: &str = "berth://status-tip";

thread_local! {
    /// The bubble; main thread only (see the module docs).
    static TIP: RefCell<Tip> = RefCell::new(Tip::new());
}

/// The pictogram under the pointer, as a bar's view reports it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusHover {
    /// The pictogram.
    pub item: StatusItem,
    /// The pictogram's centre, in logical pixels from the bar view's left.
    pub center: f64,
}

/// What the bubble's view draws: the values come from the snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusTipContent {
    /// The opening this content is for; the view sends it back once it has drawn it.
    pub opening: u32,
    /// The pictogram whose value it shows.
    pub item: StatusItem,
}

/// A pictogram under the pointer, on the bar of a monitor.
#[derive(Debug, Clone, PartialEq)]
struct Target {
    /// The monitor of the bar.
    monitor: MonitorId,
    /// The pictogram.
    item: StatusItem,
    /// Its centre, in physical pixels on the screen.
    anchor_x: i32,
}

struct Tip {
    /// Start of the clock the tracker reads.
    origin: Instant,
    tracker: StatusTipTracker,
    /// The deadline a timer already waits for.
    armed: Option<u64>,
    /// The pictogram under the pointer.
    hovered: Option<Target>,
    /// What the open bubble is for; `None` while closed.
    target: Option<Target>,
    /// Number of the current opening; a close also takes one, so that nothing still on its
    /// way for the last opening matches.
    opening: u32,
    /// The stays of the bubble: a new one after each close, so that moving to the next
    /// pictogram does not play the entrance again ([`popup::shown`]).
    session: u32,
    /// What the view was last sent; `None` while closed.
    content: Option<StatusTipContent>,
    /// The window, once created.
    window: Option<WindowHandle>,
    /// Whether the window was shown since the last close.
    shown: bool,
}

impl Tip {
    fn new() -> Tip {
        Tip {
            origin: Instant::now(),
            tracker: StatusTipTracker::default(),
            armed: None,
            hovered: None,
            target: None,
            opening: 0,
            session: 0,
            content: None,
            window: None,
            shown: false,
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

/// The bar view `label` reports the pictogram under the pointer, `None` between two or off
/// them, in a message stamped `stamp`: one sent before the last taken from that bar is
/// dropped ([`bar::pointer_from`]). Its centre goes to physical pixels with the bar
/// window's scale. A hidden bar's report counts as `None`. Main thread only.
///
/// A bubble never jumps to another screen: it closes there and opens here after the usual
/// wait. A bar the pointer already left says nothing about another bar's pictogram.
pub fn hover(app: &AppHandle, label: &str, hover: Option<StatusHover>, stamp: ReportStamp) {
    let Some(monitor) = bar::pointer_from(label, stamp) else {
        return;
    };
    let strip = bar::strip_of(&monitor).filter(|strip| strip.visible);
    let scale = app
        .get_webview_window(label)
        .and_then(|window| window.scale_factor().ok());
    let target = hover
        .zip(strip.zip(scale))
        .map(|(hover, (strip, scale))| Target {
            monitor: monitor.clone(),
            item: hover.item,
            anchor_x: strip.rect.0 + (hover.center * scale).round() as i32,
        });
    let (stale, elsewhere) = TIP.with_borrow(|t| {
        let other = |t: &Option<Target>| t.as_ref().is_some_and(|t| t.monitor != monitor);
        (
            target.is_none() && other(&t.hovered),
            target.is_some() && other(&t.target),
        )
    });
    if stale {
        return;
    }
    if elsewhere {
        // Closes there as a press would, then forgets the press at once: the pointer
        // did leave that bar's pictograms.
        let step = TIP.with_borrow_mut(|t| {
            let step = t.tracker.dismiss();
            t.tracker.hover(t.now(), None);
            step
        });
        run(app, step);
    }
    let step = TIP.with_borrow_mut(|t| {
        let item = target.as_ref().map(|target| target.item);
        t.hovered = target;
        t.tracker.hover(t.now(), item)
    });
    run(app, step);
}

/// The bar view `label` asks to close the bubble (a press on the status button), in a
/// message stamped `stamp` that counts among its hovers. Main thread only.
pub fn dismiss_from(app: &AppHandle, label: &str, stamp: ReportStamp) {
    if bar::pointer_from(label, stamp).is_some() {
        dismiss(app);
    }
}

/// Closes the bubble at once, or gives up the one about to open; it opens again only after
/// the pointer left the pictograms and came back. Main thread only.
pub fn dismiss(app: &AppHandle) {
    let step = TIP.with_borrow_mut(|t| {
        t.hovered = None;
        t.tracker.dismiss()
    });
    run(app, step);
}

/// While the bar's panel window shows something (`on`), closes the bubble and opens none;
/// once it shows nothing, a pointer still resting on a pictogram opens it after the usual
/// wait. Main thread only.
pub fn block(app: &AppHandle, on: bool) {
    let step = TIP.with_borrow_mut(|t| {
        let now = t.now();
        t.tracker.block(on, now)
    });
    run(app, step);
}

/// The bar of `monitor` closes or hides: a bubble open or about to open on it closes, and
/// the press that may have ended its hover is forgotten, since the pointer cannot rest on
/// a bar that is gone. Main thread only; never while the bars' registry is borrowed.
pub fn fold(app: &AppHandle, monitor: &MonitorId) {
    let on = |t: &Option<Target>| t.as_ref().is_some_and(|t| t.monitor == *monitor);
    let step = TIP.with_borrow_mut(|t| {
        if !on(&t.target) && !on(&t.hovered) {
            return TipStep::Keep;
        }
        t.hovered = None;
        let step = t.tracker.dismiss();
        let now = t.now();
        t.tracker.hover(now, None);
        step
    });
    run(app, step);
}

/// What the view was last sent, for its first paint; `None` while closed. Main thread only.
pub fn current() -> Option<StatusTipContent> {
    TIP.with_borrow(|t| t.content)
}

/// The view has drawn `opening` on a card of size `card` (logical pixels): places the
/// window under the pictogram ([`status_tip_place`]) and shows it, without activating it.
/// A repeat for the same opening places it again, for a card whose size changed. An
/// answer for an older opening is dropped; a bar gone or hidden, or a screen unknown,
/// closes the bubble. Main thread only.
pub fn ready(app: &AppHandle, opening: u32, card: PanelSize) {
    let drawn = TIP.with_borrow(|t| {
        let current = t.content.is_some_and(|c| c.opening == opening);
        current.then_some((t.window?, t.target.clone()?, t.session, t.shown))
    });
    let Some((window, target, session, shown)) = drawn else {
        return;
    };
    let strip = bar::strip_of(&target.monitor).filter(|strip| strip.visible);
    let monitor = berth_shell::monitors()
        .iter()
        .map(monitor_info)
        .find(|m| m.id == target.monitor);
    let (Some(strip), Some(monitor)) = (strip, monitor) else {
        dismiss(app);
        return;
    };
    let scale = monitor.dpi_scale;
    let physical = |v: f64| (v * scale).round() as i32;
    let (_, top, _, height) = strip.rect;
    let at = status_tip_place(
        target.anchor_x,
        top + height,
        (physical(card.width), physical(card.height)),
        monitor.bounds,
        scale,
    );
    let Rect { x, y, w, h } = around(at, popup::glass_on(LABEL), scale);
    windows::place(window, (x, y, w, h));
    if !shown {
        TIP.with_borrow_mut(|t| t.shown = true);
        berth_shell::set_layer(&[window], true);
        berth_shell::show(window);
    }
    popup::shown(
        app,
        LABEL,
        Some(session),
        (target.anchor_x, at.y),
        (x, y, w, h),
    );
}

/// The window around the bubble's `card` (physical pixels): the card plus the room its
/// shadow needs, none under glass ([`preview_window_margin`]), as the preview's.
fn around(card: Rect, glass: bool, scale: f64) -> Rect {
    let (side, below) = preview_window_margin(glass);
    let (side, below) = (
        (side * scale).round() as i32,
        (below * scale).round() as i32,
    );
    Rect {
        x: card.x - side,
        y: card.y,
        w: card.w + 2 * side,
        h: card.h + below,
    }
}

/// Posts `f` to the main thread.
pub fn later(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    windows::later(app, "status-tip", f);
}

/// Carries out the tracker's `step`, then waits for its next deadline.
///
/// A hover still on its way when a press dismissed the bubble would open it again during a
/// drag: nothing opens while the primary button is down.
fn run(app: &AppHandle, step: TipStep) {
    match step {
        TipStep::Keep => {}
        TipStep::Open(_) if berth_shell::primary_button_down() => dismiss(app),
        TipStep::Open(item) => open(app, item),
        TipStep::Close => close(app),
    }
    arm(app);
}

/// Opens the bubble on the hovered pictogram `item`, or moves it there: a new opening,
/// sent to the view, which answers once drawn ([`ready`]). The window stays where it is
/// meanwhile.
fn open(app: &AppHandle, item: StatusItem) {
    let opening = TIP.with_borrow_mut(|t| {
        t.target = t.hovered.clone().filter(|h| h.item == item);
        // Moved off the pictogram since: nothing to open.
        t.target.as_ref()?;
        let content = StatusTipContent {
            opening: t.next_opening(),
            item,
        };
        t.content = Some(content);
        Some(content)
    });
    let Some(content) = opening else {
        dismiss(app);
        return;
    };
    if let Err(e) = window(app) {
        log::line(&format!("status-tip: {e}"));
        dismiss(app);
        return;
    }
    watch_network(app, item == StatusItem::Network);
    if let Err(e) = app.emit_to(LABEL, STATUS_TIP_EVENT, content) {
        log::line(&format!("status-tip: {e}"));
    }
}

/// Has the bubble leave ([`popup::leave`]), forgets what it showed, and stops wanting the
/// network source for it.
fn close(app: &AppHandle) {
    let shown = TIP.with_borrow_mut(|t| {
        t.target = None;
        t.content = None;
        t.next_opening();
        t.session = t.session.wrapping_add(1);
        std::mem::take(&mut t.shown)
    });
    if shown {
        popup::leave(app, LABEL);
    }
    watch_network(app, false);
}

/// Tells the core whether the bubble shows the network. Takes the core's lock; nothing to
/// save or publish: it changes what the network source measures, not the settings or the
/// snapshot.
fn watch_network(app: &AppHandle, on: bool) {
    app.state::<Shared>().lock().set_network_watch(on);
}

/// The bubble's window, created on the first opening.
fn window(app: &AppHandle) -> tauri::Result<WindowHandle> {
    if let Some(window) = TIP.with_borrow(|t| t.window) {
        return Ok(window);
    }
    let window = window::create(app)?;
    TIP.with_borrow_mut(|t| t.window = Some(window));
    Ok(window)
}

/// Starts a timer for the tracker's deadline unless one already waits for it. A timer whose
/// deadline moved still ticks, which changes nothing.
fn arm(app: &AppHandle) {
    let wait = TIP.with_borrow_mut(|t| {
        let due = t.tracker.deadline();
        if due == t.armed {
            return None;
        }
        t.armed = due;
        due.map(|due| (due, Duration::from_millis(due.saturating_sub(t.now()))))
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
    let step = TIP.with_borrow_mut(|t| {
        if t.armed == Some(due) {
            t.armed = None;
        }
        t.tracker.tick(t.now())
    });
    run(app, step);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opaque_bubble_keeps_room_for_its_shadow() {
        let card = Rect {
            x: 900,
            y: 44,
            w: 160,
            h: 50,
        };
        let (side, below) = preview_window_margin(false);
        let scale = 1.5;
        let (side, below) = (
            (side * scale).round() as i32,
            (below * scale).round() as i32,
        );
        assert_eq!(
            around(card, false, scale),
            Rect {
                x: 900 - side,
                y: 44,
                w: 160 + 2 * side,
                h: 50 + below,
            }
        );
        assert_eq!(around(card, true, scale), card);
    }
}
