//! An Explorer restart seen by the spy: the icons marked when it starts, the sweep that
//! ends it, and the single second ask for icons taken away meanwhile (see
//! [`Sweep`](berth_core::bar::Sweep)). Runs on the tray thread.

use berth_core::bar::{early_re_adds, stale, Known, Sweep};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{IsWindow, KillTimer, PostMessageW, SetTimer};

use super::data::{Command, Entry};
use super::spy::{begin_restart_trace, emit, now_ms, taskbar_created, ICONS, SWEEP, SWEEP_TIMER};
use super::{TrayEvent, TrayIconId};
use crate::log::log_line;

/// How long the applications asked a second time have to send their icons before those
/// still missing are dropped: the same answer time as the sweep's.
const RETRY_MS: u32 = 5000;
/// The timer that ends the final check. Distinct from the topmost, sweep and prune timers.
pub(super) const RETRY_TIMER: usize = 4;

/// Marks the icons known now as from before an Explorer restart (see [`Sweep`](berth_core::bar::Sweep)), and holds
/// out those already re-added since, before the restart was seen.
pub(super) fn mark_restart() {
    let now = now_ms();
    let known: Vec<Known> = ICONS.with_borrow(|icons| {
        icons
            .values()
            .map(|e| Known {
                id: e.info.id,
                identity: e.identity(),
                clickable: e.info.clickable,
                first_ms: e.first_ms,
                added_ms: e.added_ms,
            })
            .collect()
    });
    let fresh = SWEEP.with_borrow_mut(|sweep| {
        if sweep.active() {
            return Vec::new();
        }
        let no_callback = known
            .iter()
            .filter(|icon| !icon.clickable)
            .map(|icon| icon.identity.clone());
        sweep.restart(
            known.iter().map(|icon| icon.id),
            no_callback.collect::<Vec<_>>(),
        );
        begin_restart_trace();
        early_re_adds(&known, now)
    });
    for id in fresh {
        let held = ICONS.with_borrow_mut(|icons| {
            icons.get_mut(&id).map(|e| {
                e.hold();
                e.clone()
            })
        });
        if let Some(entry) = held {
            SWEEP.with_borrow_mut(|sweep| {
                sweep.hold(&entry.identity(), Command::Add, true, entry.name())
            });
            emit(TrayEvent::Upsert(entry.info));
        }
    }
}

/// Ends the sweep: drops the icons no application sent since the restart and whose owner
/// window is gone, and names in the run log those dropped, those kept that did not answer
/// Berth's broadcast, and those that left the list otherwise (see [`Sweep`](berth_core::bar::Sweep)).
pub(super) fn finish_sweep(window: HWND) {
    // SAFETY: the timer is this thread's window's; a timer already killed is harmless.
    let _ = unsafe { KillTimer(Some(window), SWEEP_TIMER) };
    // SAFETY: `IsWindow` takes any handle by value; a stale one answers false.
    let owner_alive =
        |id: &TrayIconId| unsafe { IsWindow(Some(HWND(id.window as *mut _))) }.as_bool();
    let swept = SWEEP.with_borrow_mut(|sweep| sweep.finish(owner_alive));
    let silent: Vec<String> = swept.silent.iter().map(name_of).collect();
    let gone: Vec<String> = swept.gone.iter().map(name_of).collect();
    log_line(&format!(
        "tray: after the restart, gone (owner window closed) {gone:?}; kept without answering \
         Berth {silent:?}; removed or hidden by their application {:?}; first met without a \
         callback, not listed until they give one {:?}; held out, re-added with a callback \
         after a restart {:?}",
        swept.left, swept.unclickable, swept.held,
    ));
    for &id in &swept.gone {
        drop_icon(id);
    }
    if swept.retry.is_empty() {
        return;
    }
    let message = taskbar_created();
    // To the owner windows only, not a broadcast: every other application answered.
    for owner in swept.windows_to_ask() {
        let target = Some(HWND(owner as *mut _));
        // SAFETY: integers only; a window gone since makes the call fail.
        if let Err(error) = unsafe { PostMessageW(target, message, WPARAM(0), LPARAM(0)) } {
            log_line(&format!(
                "tray: second ask not delivered to {owner:#x}: {error}"
            ));
        }
    }
    let names: Vec<String> = swept.retry.iter().map(name_of).collect();
    log_line(&format!("tray: asked for again a second time {names:?}"));
    // SAFETY: the window is this thread's; no callback, so WM_TIMER is posted.
    unsafe { SetTimer(Some(window), RETRY_TIMER, RETRY_MS, None) };
}

/// Ends the final check after the second ask: drops the icons their application still has
/// not sent, and names them in the run log. Nothing is asked again.
pub(super) fn finish_retry(window: HWND) {
    // SAFETY: the timer is this thread's window's; a timer already killed is harmless.
    let _ = unsafe { KillTimer(Some(window), RETRY_TIMER) };
    let dropped = SWEEP.with_borrow_mut(Sweep::finish_retry);
    if dropped.is_empty() {
        return;
    }
    let names: Vec<String> = dropped.iter().map(name_of).collect();
    log_line(&format!(
        "tray: after asking a second time, not sent again, dropped {names:?}"
    ));
    for id in dropped {
        drop_icon(id);
    }
}

/// The run log's name of icon `id`; empty when it is not kept.
fn name_of(id: &TrayIconId) -> String {
    ICONS.with_borrow(|icons| icons.get(id).map_or_else(String::new, Entry::name))
}

/// Removes icon `id` from the kept icons and reports it, unless it is already gone.
fn drop_icon(id: TrayIconId) {
    if ICONS.with_borrow_mut(|icons| icons.remove(&id)).is_some() {
        emit(TrayEvent::Remove(id));
    }
}

/// Drops icons whose owner window is gone, unless a sweep is under way (the sweep
/// decides that itself). Runs on the tray thread, from the prune timer.
pub(super) fn prune_gone() {
    if SWEEP.with_borrow(|sweep| sweep.active()) {
        return;
    }
    let ids: Vec<TrayIconId> = ICONS.with_borrow(|icons| icons.keys().copied().collect());
    // SAFETY: `IsWindow` takes any handle by value; a stale one answers false.
    let owner_alive =
        |id: &TrayIconId| unsafe { IsWindow(Some(HWND(id.window as *mut _))) }.as_bool();
    let gone = stale(ids, owner_alive);
    if gone.is_empty() {
        return;
    }
    let mut names = Vec::with_capacity(gone.len());
    for id in &gone {
        let name = ICONS.with_borrow_mut(|icons| {
            icons
                .remove(id)
                .map(|entry| entry.name())
                .unwrap_or_default()
        });
        names.push(name);
        emit(TrayEvent::Remove(*id));
    }
    log_line(&format!(
        "tray: dropped {} icon(s) whose owner window is gone {names:?}",
        gone.len()
    ));
}
