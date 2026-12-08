//! An Explorer restart seen by the spy: the icons marked when it starts, and the sweep that
//! ends it (see [`Sweep`](berth_core::bar::Sweep)). Runs on the tray thread.

use berth_core::bar::{early_re_adds, stale, Known};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{IsWindow, KillTimer};

use super::data::{Command, Entry};
use super::spy::{begin_restart_trace, emit, now_ms, ICONS, SWEEP, SWEEP_TIMER};
use super::{TrayEvent, TrayIconId};
use crate::log::log_line;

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
    let name = |id: &TrayIconId| {
        ICONS.with_borrow(|icons| icons.get(id).map_or_else(String::new, Entry::name))
    };
    let silent: Vec<String> = swept.silent.iter().map(name).collect();
    let gone: Vec<String> = swept.gone.iter().map(name).collect();
    log_line(&format!(
        "tray: after the restart, gone (owner window closed) {gone:?}; kept without answering \
         Berth {silent:?}; removed or hidden by their application {:?}; first met without a \
         callback, not listed until they give one {:?}; held out, re-added with a callback \
         after a restart {:?}",
        swept.left, swept.unclickable, swept.held,
    ));
    for id in swept.gone {
        ICONS.with_borrow_mut(|icons| icons.remove(&id));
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
