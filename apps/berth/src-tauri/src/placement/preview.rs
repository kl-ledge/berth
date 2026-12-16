//! The drag's preview: an [`AccentFrame`] on the place the dragged window would take.
//!
//! It is drawn as the mockup draws it (spec lot A §5): a frame stroked with Berth's accent
//! and filled with it at 12 %, no glass whatever the « Transparence » slider. It lives on
//! the main thread, made at the first drag that reaches a zone, then hidden and shown
//! again. While Ctrl is held it goes just below the zone layer ([`super::zones`]), so the
//! outlines show over it. It decides no geometry: [`super::drag`] says where it goes and
//! what it stands below.
//!
//! Each time it comes into view, or goes to another place, it appears there again
//! ([`ghost_frame`], one step per frame of [`frames::animate`]) at the motion level then
//! in force. The theme and the accent are read each time it comes into view, so a change
//! shows at the next drag.

use std::cell::RefCell;

use berth_core::layout::Rect;
use berth_core::motion::MotionLevel;
use berth_shell::{AccentFrame, FrameStyle, WindowHandle};
use tauri::{AppHandle, Manager};

use super::ghost::{ghost_frame, GhostFrame};
use crate::{frames, log, motion, surface};

/// The appearance's key in the frame loop.
const KEY: &str = "placement-ghost";

/// Where the preview goes: the place, in physical pixels, and the scale of its screen
/// (1.0 at 96 DPI), which sizes the stroke and the corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ghost {
    /// The place the dragged window would take.
    pub rect: Rect,
    /// The DPI scale of the screen it is on.
    pub dpi_scale: f64,
}

/// The preview's frame and what it shows.
struct Preview {
    frame: AccentFrame,
    /// The accent read when it last came into view.
    rgb: [u8; 3],
    /// Where it shows or appears, `None` while hidden.
    target: Option<Ghost>,
    /// The step of the appearance shown last.
    now: GhostFrame,
    /// The window it stands just under.
    above: WindowHandle,
}

thread_local! {
    static PREVIEW: RefCell<Option<Preview>> = const { RefCell::new(None) };
}

/// Shows the preview on `at`, just under `above`, or hides it at once (`None`). A new
/// place, or coming into view, starts the appearance there again; the same place only
/// puts it under `above` (Ctrl pressed or released), where it goes on appearing.
pub fn show(app: &AppHandle, at: Option<Ghost>, above: WindowHandle) {
    let Some(ghost) = at else {
        hide();
        return;
    };
    let moved = PREVIEW.with_borrow_mut(|preview| {
        if preview.is_none() {
            *preview = open(above);
        }
        let p = preview.as_mut()?;
        p.above = above;
        if p.target.is_some_and(|t| t.rect == ghost.rect) {
            put(p);
            return None;
        }
        let entering = p.target.is_none();
        p.target = Some(ghost);
        Some(entering)
    });
    let Some(entering) = moved else {
        return;
    };
    if entering {
        let dark = surface::theme(app.webview_windows().into_values().next()) != Some("light");
        let rgb = surface::accent_rgb(dark);
        PREVIEW.with_borrow_mut(|preview| {
            if let Some(p) = preview {
                p.rgb = rgb;
            }
        });
    }
    // The level reads the core's lock: here under no lock and no borrow.
    let level = motion::level(app);
    let target = ghost.rect;
    let (first, more) = ghost_frame(level, target, 0.0);
    step(first);
    if !more {
        frames::stop(KEY);
        return;
    }
    frames::animate(app, KEY, move |_, elapsed_ms| {
        let (frame, more) = ghost_frame(level, target, elapsed_ms);
        step(frame);
        more
    });
    if !frames::ticking() {
        // The frame loop could not start: the preview stands at its place at once.
        step(ghost_frame(MotionLevel::None, target, 0.0).0);
    }
}

/// Hides the preview at once and ends its appearance.
fn hide() {
    frames::stop(KEY);
    PREVIEW.with_borrow_mut(|preview| {
        if let Some(p) = preview.as_mut().filter(|p| p.target.is_some()) {
            berth_shell::hide(p.frame.handle());
            p.target = None;
        }
    });
}

/// Shows `frame`, one step of the appearance, if the preview is still in view.
fn step(frame: GhostFrame) {
    PREVIEW.with_borrow_mut(|preview| {
        if let Some(p) = preview.as_mut().filter(|p| p.target.is_some()) {
            p.now = frame;
            put(p);
        }
    });
}

/// Puts the preview's current step on screen, just under its `above`.
fn put(p: &Preview) {
    let Some(ghost) = p.target else {
        return;
    };
    let style = FrameStyle::at_scale(p.rgb, ghost.dpi_scale);
    let Rect { x, y, w, h } = p.now.rect;
    if let Err(e) = p
        .frame
        .show_below((x, y, w, h), style, p.now.opacity, p.above)
    {
        log::line(&format!("placement preview: {e}"));
    }
}

/// Opens the preview's frame, hidden and unowned.
fn open(above: WindowHandle) -> Option<Preview> {
    let frame = AccentFrame::open()
        .map_err(|e| log::line(&format!("placement preview: {e}")))
        .ok()?;
    log::line(&format!(
        "placement preview: \"{}\" open (hwnd {:#x})",
        berth_shell::ACCENT_FRAME_TITLE,
        frame.handle().0
    ));
    Some(Preview {
        frame,
        rgb: surface::accent_rgb(true),
        target: None,
        now: GhostFrame {
            rect: Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
            },
            opacity: 0,
        },
        above,
    })
}

/// Closes the preview. Main thread only.
pub fn close() {
    frames::stop(KEY);
    PREVIEW.take();
}
