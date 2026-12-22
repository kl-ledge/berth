//! The one low-level keyboard hook of window placement: the Ctrl left-Alt chords always,
//! and the four Win+arrows while Berth has turned Windows' snapping off.
//!
//! `RegisterHotKey` cannot take the Win+arrows (Explorer holds every one), and with
//! snapping off Windows no longer acts on Win+← and →. Win+↑ and Win+↓ would still
//! maximize and minimize; the hook takes them too, so that every arrow may change screen
//! (ADR 0011). `RegisterHotKey` cannot take the Ctrl Alt chords either, as it reads AltGr
//! as Ctrl plus Alt: the hook sees the sided Alt keys, so AltGr typing always passes
//! (issue #67).
//!
//! Two threads. The hook's thread (`berth-shell-keyboard`) asks [`PlacementKeys`] for a
//! verdict on each key event and, for a place, only sends a [`Job`] over a channel: the hook must answer within
//! `LowLevelHooksTimeout` or Windows removes it. The `placement-keys` thread receives it and
//! moves the window in front through [`super::step_press`] or [`super::press`], which end on
//! `place`; that may wait up to 300 ms for a maximized window to be restored, which is why
//! it is neither the hook's thread nor the main one.

use std::sync::{mpsc, Mutex, MutexGuard};
use std::thread;

use berth_shell::{KeyEvent, KeyboardHook};
use tauri::AppHandle;

use super::decide::{Job, PlacementKeys};
#[cfg(debug_assertions)]
use super::win_arrows::{bench_mode, BENCH_ENV};
use crate::log;

/// The hook, from [`start`] to [`stop`].
static HOOK: Mutex<Option<KeyboardHook>> = Mutex::new(None);

/// Starts the placing thread, then installs the hook. A refusal is logged and leaves the
/// chords and, with snapping off, Win+← and Win+→ doing nothing, as without Berth, and
/// Win+↑ and Win+↓ to Windows. With `snapping_off` false the hook takes the chords only.
pub fn start(app: &AppHandle, snapping_off: bool) {
    let (jobs, received) = mpsc::channel::<Job>();
    let handle = app.clone();
    let worker = thread::Builder::new()
        .name("placement-keys".into())
        // Ends when the hook's closure, which holds the sender, is dropped.
        .spawn(move || {
            received.iter().for_each(|job| match job {
                Job::Step(direction) => super::step_press(&handle, direction),
                Job::Place(key) => super::press(&handle, key),
            })
        });
    if let Err(e) = worker {
        log::line(&format!("placement: keys thread: {e}"));
        return;
    }
    // A release build does not read the variable at all: its name is not in the binary.
    #[cfg(debug_assertions)]
    let bench = bench_mode(true, std::env::var_os(BENCH_ENV).as_deref());
    #[cfg(not(debug_assertions))]
    let bench = false;
    if bench {
        log::line("placement: bench mode, injected keys count as physical for the placement keys");
    }
    let mut keys = PlacementKeys::new(snapping_off, bench);
    // The swallow stays even with the placing thread gone (a panic in a placement): a
    // press already swallowed must keep its release, or the key would stay down.
    let mut lost = false;
    let mut send = move |job: Job| {
        if jobs.send(job).is_err() && !std::mem::replace(&mut lost, true) {
            log::line("placement: the keys thread is gone, the placement keys place nothing");
        }
    };
    let on_key = move |event: KeyEvent| {
        let placeable = || {
            let front = berth_shell::foreground_window();
            front.is_some_and(crate::windows::placeable)
        };
        let (answer, job) = keys.decide(event, placeable);
        if let Some(job) = job {
            send(job);
        }
        answer
    };
    match KeyboardHook::start(on_key) {
        Ok(hook) => *lock() = Some(hook),
        Err(e) => log::line(&format!("placement: keyboard hook: {e}")),
    }
}

/// Removes the hook and joins its thread, at the exit, from any thread. The placing thread
/// is not joined: it ends on its own once the hook's sender is gone, after at most the
/// placement it is running and those still queued (each bounded by the 300 ms restore
/// wait), and the process may end first, which costs a window not placed. A crash needs
/// nothing: the hook goes with the process (see `berth_shell::KeyboardHook`).
pub fn stop() {
    let hook = lock().take();
    drop(hook);
}

fn lock() -> MutexGuard<'static, Option<KeyboardHook>> {
    HOOK.lock().unwrap_or_else(|e| e.into_inner())
}
