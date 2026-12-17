//! The one frame loop: every window animation runs from here, paced by the DWM.
//!
//! A `berth-frames` thread waits for each frame ([`berth_shell::wait_for_frame`], a 16 ms
//! sleep when it cannot) and posts one step to the main thread, which owns the windows.
//! The thread lives while an animation runs. One step is in flight at most: a busy main
//! thread skips frames, each animation's clock keeps the pace. A step runs with no borrow
//! of the timeline held, so it may call windows (which deliver messages) or start another
//! animation. The dock's slide keeps its own ticker (`dock/slide.rs`).

mod timeline;

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use tauri::AppHandle;

use crate::log;
use timeline::Timeline;

/// One animation's step: given the app and the milliseconds since it started, true to go
/// on.
type Step = Box<dyn FnMut(&AppHandle, f64) -> bool>;

/// The running loop: its timeline and its thread's life flag.
struct Loop {
    line: Timeline<Step>,
    alive: Option<Arc<AtomicBool>>,
}

thread_local! {
    /// The animations running; main thread only.
    static LOOP: RefCell<Loop> = const {
        RefCell::new(Loop { line: Timeline::new(), alive: None })
    };
}

/// Runs `step` on every frame until it returns false; `step(app, elapsed_ms)` gets the
/// milliseconds since this call. Starting the same `key` again replaces the animation and
/// restarts its clock. Main thread only. When the frame thread cannot start, the
/// animation is dropped without a step: callers set their final state themselves.
pub fn animate(
    app: &AppHandle,
    key: &'static str,
    step: impl FnMut(&AppHandle, f64) -> bool + 'static,
) {
    LOOP.with_borrow_mut(|l| l.line.insert(key, Instant::now(), Box::new(step)));
    begin(app);
}

/// Ends the animation under `key`, if any; the thread ends with the last one. Main thread
/// only.
pub fn stop(key: &'static str) {
    LOOP.with_borrow_mut(|l| l.line.remove(key));
    end_if_idle();
}

/// Whether the frame thread runs: false right after [`animate`] means it could not start
/// and the animation was dropped. Main thread only.
pub fn ticking() -> bool {
    LOOP.with_borrow(|l| l.alive.is_some())
}

/// Starts the thread unless one runs. A failure to spawn is logged and the animations
/// are dropped: the windows simply stand where they are.
fn begin(app: &AppHandle) {
    if LOOP.with_borrow(|l| l.alive.is_some()) {
        return;
    }
    let alive = Arc::new(AtomicBool::new(true));
    let pending = Arc::new(AtomicBool::new(false));
    let (ticking, app_handle) = (Arc::clone(&alive), app.clone());
    let spawned = thread::Builder::new()
        .name("berth-frames".into())
        .spawn(move || {
            while ticking.load(Ordering::SeqCst) {
                if !berth_shell::wait_for_frame() {
                    thread::sleep(Duration::from_millis(16));
                }
                if pending.swap(true, Ordering::SeqCst) {
                    continue;
                }
                let (posted, pending) = (app_handle.clone(), Arc::clone(&pending));
                let sent = app_handle.run_on_main_thread(move || {
                    pending.store(false, Ordering::SeqCst);
                    frame(&posted);
                });
                if sent.is_err() {
                    break;
                }
            }
        });
    match spawned {
        Ok(_) => LOOP.with_borrow_mut(|l| l.alive = Some(alive)),
        Err(e) => {
            log::line(&format!("frames: {e}"));
            LOOP.with_borrow_mut(|l| l.line = Timeline::new());
        }
    }
}

/// One frame: every animation steps once, none under a borrow.
fn frame(app: &AppHandle) {
    let now = Instant::now();
    let due = LOOP.with_borrow_mut(|l| l.line.take_due(now));
    for (key, elapsed, start, mut step) in due {
        // An earlier step may have stopped or restarted this key: no late step.
        if LOOP.with_borrow(|l| l.line.cancelled(key)) {
            continue;
        }
        if step(app, elapsed) {
            LOOP.with_borrow_mut(|l| l.line.put_back(key, start, step));
        }
    }
    LOOP.with_borrow_mut(|l| l.line.finish_frame());
    end_if_idle();
}

/// Ends the thread once nothing runs; never mid-frame, when the timeline is only
/// temporarily empty.
fn end_if_idle() {
    LOOP.with_borrow_mut(|l| {
        if !l.line.in_frame() && l.line.is_empty() {
            if let Some(alive) = l.alive.take() {
                alive.store(false, Ordering::SeqCst);
            }
        }
    });
}
