//! The icon messages the spy receives: read, recorded in the kept icons, passed on to
//! Explorer, then reported. Runs on the tray thread, inside the spy's window procedure.

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{HICON, WM_COPYDATA};

use super::data::{
    icon_position_reply, parse_icon_position, parse_notify, Command, CopyData, Entry, Notify,
};
use super::relay::{explorer_tray, forward};
use super::spy::{emit, ICONS, SWEEP};
use super::{TrayEvent, TrayIconId};
use crate::app_info::executable_name;
use crate::drag::cursor_position;
use crate::image::icon_png;
use crate::log::log_line;
use crate::monitors::scale_at;
use crate::process::window_image_path;

/// Handles one `WM_COPYDATA` of kind `kind` carrying `bytes`; returns the answer.
pub(super) fn copy_data(kind: CopyData, bytes: &[u8], wparam: WPARAM, lparam: LPARAM) -> isize {
    if kind == CopyData::IconPosition {
        return parse_icon_position(bytes).map_or(0, |corner| {
            let cursor = cursor_position();
            icon_position_reply(corner, cursor, scale_at(cursor))
        });
    }
    // Read before Explorer gets the message: the icon handle is valid while the sending
    // application waits for this answer.
    let event = match kind {
        CopyData::NotifyIcon => parse_notify(bytes).and_then(record),
        _ => None,
    };
    let answer = explorer_tray().and_then(|tray| {
        let answer = forward(tray, WM_COPYDATA, wparam, lparam);
        if answer.is_none() {
            log_line(&format!("tray: Explorer did not answer a {kind:?} message"));
        }
        answer
    });
    if let Some(event) = event {
        emit(event);
    }
    answer.unwrap_or_else(|| kind.reply_without_explorer())
}

/// Applies one icon call to the kept icons; returns the event to report.
fn record(notify: Notify) -> Option<TrayEvent> {
    let id = TrayIconId {
        window: notify.window,
        uid: notify.uid,
    };
    if notify.command == Command::Remove {
        SWEEP.with_borrow_mut(|sweep| sweep.removed(id));
        return ICONS
            .with_borrow_mut(|icons| icons.remove(&id))
            .map(|_| TrayEvent::Remove(id));
    }
    SWEEP.with_borrow_mut(|sweep| sweep.seen(id));
    // Win32 reads first, outside any borrow.
    let png = notify.icon.map(|icon| icon_png(HICON(icon as *mut _)));
    let exe_path = (!ICONS.with_borrow(|icons| icons.contains_key(&id)))
        .then(|| window_image_path(id.window))
        .flatten()
        .unwrap_or_default();
    let app_name = executable_name(&exe_path);
    ICONS.with_borrow_mut(|icons| {
        let entry = icons
            .entry(id)
            .or_insert_with(|| Entry::new(id, exe_path, app_name));
        entry.apply(&notify, png);
        Some(TrayEvent::Upsert(entry.info.clone()))
    })
}
