//! The four Win+arrows through a low-level keyboard hook, while Berth has turned Windows'
//! snapping off.
//!
//! `RegisterHotKey` cannot take them (Explorer holds every Win+arrow), and with snapping
//! off Windows no longer acts on Win+← and →. Win+↑ and Win+↓ would still maximize and
//! minimize; the hook takes them too, so that every arrow may change screen (ADR 0011).
//!
//! Two threads. The hook's thread (`berth-shell-keyboard`) asks [`WinArrows`] for a
//! verdict on each key event and, for a step, only sends its direction over a channel: the
//! hook must answer within `LowLevelHooksTimeout` or Windows removes it. The
//! `placement-win-arrows` thread receives it and moves the window in front through
//! [`super::step_press`], which ends on the path of the Ctrl Alt chords; that may wait up to 300 ms for a maximized window to be restored,
//! which is why it is neither the hook's thread nor the main one.

use std::sync::{mpsc, Mutex, MutexGuard};
use std::thread;

use berth_core::placement::Direction;
use berth_shell::{KeyAnswer, KeyEvent, KeyboardHook};
use tauri::AppHandle;

#[cfg(debug_assertions)]
use super::win_arrows::{bench_mode, BENCH_ENV};
use super::win_arrows::{Verdict, WinArrows};
use crate::log;

/// The hook, from [`start`] to [`stop`].
static HOOK: Mutex<Option<KeyboardHook>> = Mutex::new(None);

/// Starts the placing thread, then installs the hook. A refusal is logged and leaves
/// Win+← and Win+→ doing nothing, as without Berth while snapping is off, and Win+↑ and
/// Win+↓ to Windows.
pub fn start(app: &AppHandle) {
    let (steps, received) = mpsc::channel::<Direction>();
    let handle = app.clone();
    let worker = thread::Builder::new()
        .name("placement-win-arrows".into())
        // Ends when the hook's closure, which holds the sender, is dropped.
        .spawn(move || {
            received
                .iter()
                .for_each(|direction| super::step_press(&handle, direction))
        });
    if let Err(e) = worker {
        log::line(&format!("placement: Win+arrows thread: {e}"));
        return;
    }
    // A release build does not read the variable at all: its name is not in the binary.
    #[cfg(debug_assertions)]
    let bench = bench_mode(true, std::env::var_os(BENCH_ENV).as_deref());
    #[cfg(not(debug_assertions))]
    let bench = false;
    if bench {
        log::line("placement: bench mode, injected keys count as physical for Win+arrows");
    }
    let mut arrows = WinArrows::new(bench);
    // The swallow stays even with the placing thread gone (a panic in a placement): a
    // press already swallowed must keep its release, or the key would stay down.
    let mut lost = false;
    let on_key = move |event: KeyEvent| {
        let placeable = || {
            let front = berth_shell::foreground_window();
            front.is_some_and(berth_shell::placeable)
        };
        match arrows.verdict(event, placeable) {
            Verdict::Pass => KeyAnswer::Pass,
            Verdict::Swallow => KeyAnswer::Swallow,
            Verdict::SwallowAndStep(direction) => {
                if steps.send(direction).is_err() && !std::mem::replace(&mut lost, true) {
                    log::line("placement: the Win+arrows thread is gone, Win+arrows place nothing");
                }
                KeyAnswer::Swallow
            }
            Verdict::PassAfterNeutralKey => KeyAnswer::PassAfterNeutralKey,
        }
    };
    match KeyboardHook::start(on_key) {
        Ok(hook) => *lock() = Some(hook),
        Err(e) => log::line(&format!("placement: Win+arrows hook: {e}")),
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
