//! The icon messages the spy receives: read, recorded in the kept icons, passed on to
//! Explorer, then reported. Runs on the tray thread, inside the spy's window procedure.

use berth_core::bar::{restart_call_line, reuses_entry, Phase, RestartCall as TracedCall};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{HICON, WM_COPYDATA};

use super::data::{
    icon_position_reply, parse_icon_position, parse_notify, Command, CopyData, Entry, Notify,
};
use super::relay::{explorer_tray, forward};
use super::spy::{emit, now_ms, restart_trace_elapsed_ms, take_restart_trace_line, ICONS, SWEEP};
use super::{TrayEvent, TrayIconId};
use crate::app_info::executable_name;
use crate::drag::cursor_position;
use crate::image::icon_png;
use crate::log::log_line;
use crate::monitors::scale_at;
use crate::process::{window_image_path, window_pid};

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
    let (event, traced) = match kind {
        CopyData::NotifyIcon => parse_notify(bytes).map(record).unwrap_or((None, None)),
        _ => (None, None),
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
    if let Some(traced) = traced {
        log_restart_call(&traced, answer);
    }
    answer.unwrap_or_else(|| kind.reply_without_explorer())
}

/// One icon call logged while a sweep is under way.
struct RestartCall {
    command: Command,
    window: isize,
    uid: u32,
    exe: String,
    callback: bool,
    hidden: Option<bool>,
    phase: Phase,
}

/// Applies one icon call to the kept icons; returns the event to report and, during a
/// sweep, the line to log once Explorer has answered.
fn record(notify: Notify) -> (Option<TrayEvent>, Option<RestartCall>) {
    let id = TrayIconId {
        window: notify.window,
        uid: notify.uid,
    };
    // Before `seen` or `left`: the phase is where the call arrived, not where it leaves.
    let phase = SWEEP.with_borrow(|sweep| sweep.phase(id));
    if notify.command == Command::Remove {
        let stored = ICONS.with_borrow(|icons| {
            icons
                .get(&id)
                .map(|e| (e.info.exe_path.clone(), e.name(), e.listed()))
        });
        let Some((exe, name, was_listed)) = stored else {
            return (None, restart_call(&notify, id, String::new(), phase));
        };
        // A listed icon taken away during a restart stays listed until the sweep asks its
        // application once more (B0 trace of #12).
        if SWEEP.with_borrow_mut(|sweep| sweep.left(id, name, was_listed)) {
            return (None, restart_call(&notify, id, exe, phase));
        }
        ICONS.with_borrow_mut(|icons| icons.remove(&id));
        return (
            Some(TrayEvent::Remove(id)),
            restart_call(&notify, id, exe, phase),
        );
    }
    SWEEP.with_borrow_mut(|sweep| sweep.seen(id));
    // Win32 reads first, outside any borrow. A known icon costs one process id; the
    // executable path is read only when a new entry is created.
    let png = notify.icon.map(|icon| icon_png(HICON(icon as *mut _)));
    let stored = ICONS.with_borrow(|icons| {
        icons
            .get(&id)
            .map(|e| (e.owner_pid, e.info.visible, e.listed(), e.name()))
    });
    let now_pid = stored.is_some().then(|| window_pid(id.window)).flatten();
    let was = match stored {
        Some((owner_pid, visible, was_listed, _)) if reuses_entry(owner_pid, now_pid) => {
            Some((visible, was_listed))
        }
        Some((_, _, _, name)) => {
            log_line(&format!(
                "tray: {id:?} is now owned by another process, old entry {name} dropped"
            ));
            ICONS.with_borrow_mut(|icons| icons.remove(&id));
            None
        }
        None => None,
    };
    let now = now_ms();
    let fresh = was.is_none().then(|| {
        let owner_pid = now_pid.or_else(|| window_pid(id.window)).unwrap_or(0);
        let exe_path = window_image_path(id.window).unwrap_or_default();
        let app_name = executable_name(&exe_path);
        (owner_pid, exe_path, app_name)
    });
    // The closure runs only when the key is vacant, which is when `fresh` was measured.
    // A missing measurement still inserts an empty entry: this runs inside the spy's
    // window procedure, and a panic there aborts the process.
    let (owner_pid, exe_path, app_name) =
        fresh.unwrap_or_else(|| (0, String::new(), String::new()));
    let mut entry = ICONS.with_borrow_mut(|icons| {
        let entry = icons
            .entry(id)
            .or_insert_with(|| Entry::new(id, exe_path, app_name, owner_pid, now));
        entry.apply(&notify, png);
        if notify.command == Command::Add && notify.callback.is_some() {
            entry.added_ms = Some(now);
        }
        entry.clone()
    });
    let has_callback = entry.callback.is_some();
    let held = SWEEP.with_borrow_mut(|sweep| {
        sweep.hold(
            &entry.identity(),
            notify.command,
            has_callback,
            entry.name(),
        )
    });
    if held {
        entry.hold();
        ICONS.with_borrow_mut(|icons| icons.insert(id, entry.clone()));
    }
    // A hidden icon stays as its application set it: hidden, so not listed, whatever
    // `left` answers. Only the second ask and the final check apply to it.
    SWEEP.with_borrow_mut(|sweep| match was {
        None if !has_callback => sweep.unclickable(entry.name()),
        Some((true, was_listed)) if !entry.info.visible => {
            sweep.left(id, entry.name(), was_listed);
        }
        _ => {}
    });
    let exe = entry.info.exe_path.clone();
    (
        Some(TrayEvent::Upsert(entry.info)),
        restart_call(&notify, id, exe, phase),
    )
}

fn restart_call(
    notify: &Notify,
    id: TrayIconId,
    exe: String,
    phase: Option<Phase>,
) -> Option<RestartCall> {
    phase.map(|phase| RestartCall {
        command: notify.command,
        window: id.window,
        uid: id.uid,
        exe,
        callback: notify.callback.is_some(),
        hidden: notify.hidden,
        phase,
    })
}

fn log_restart_call(call: &RestartCall, explorer_answer: Option<isize>) {
    if !take_restart_trace_line() {
        return;
    }
    log_line(&restart_call_line(
        &TracedCall {
            command: call.command,
            window: call.window,
            uid: call.uid,
            exe: &call.exe,
            callback: call.callback,
            hidden: call.hidden,
            phase: call.phase,
        },
        restart_trace_elapsed_ms(),
        explorer_answer,
    ));
}
