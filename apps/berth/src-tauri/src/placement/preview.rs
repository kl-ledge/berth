//! The drag's preview: a [`Plate`] on the place the dragged window would take.
//!
//! It lives on the main thread, made at the first drag that reaches a zone, then hidden
//! and shown again. While Ctrl is held it goes just below the zone layer
//! ([`super::zones`]), so the outlines show over its acrylic. It decides no geometry:
//! [`super::drag`] says where it goes and what it stands below.

use std::cell::RefCell;

use berth_core::layout::Rect;
use berth_shell::{Corners, Plate, WindowHandle};
use tauri::{AppHandle, Manager};

use crate::{log, surface};

thread_local! {
    static PREVIEW: RefCell<Option<Plate>> = const { RefCell::new(None) };
}

/// Shows the preview on `at`, just under `above`, or hides it (`None`).
pub fn show(app: &AppHandle, at: Option<Rect>, above: WindowHandle) {
    PREVIEW.with_borrow_mut(|preview| match at {
        Some(Rect { x, y, w, h }) => {
            if preview.is_none() {
                *preview = open(app);
            }
            if let Some(plate) = preview {
                plate.place_below((x, y, w, h), above);
            }
        }
        None => {
            if let Some(plate) = preview {
                berth_shell::hide(plate.handle());
            }
        }
    });
}

/// Opens the preview's plate, unowned, and puts the acrylic on it. A refusal is logged
/// and the plate kept: it then wears DWM's fallback tint (Ruling 12).
fn open(app: &AppHandle) -> Option<Plate> {
    let plate = Plate::open(WindowHandle(0))
        .map_err(|e| log::line(&format!("placement preview: {e}")))
        .ok()?;
    if surface::wear(
        plate.handle(),
        Some(Corners::Round),
        surface::theme(app.webview_windows().into_values().next()),
    ) {
        log::line(&format!(
            "placement preview: \"{}\" open, acrylic accepted (hwnd {:#x})",
            berth_shell::PLATE_TITLE,
            plate.handle().0
        ));
    } else {
        log::line("placement preview: acrylic refused, DWM's fallback tint shows");
    }
    Some(plate)
}

/// Closes the preview. Main thread only.
pub fn close() {
    PREVIEW.take();
}
