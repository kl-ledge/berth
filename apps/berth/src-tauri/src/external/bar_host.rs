//! The hidden window that runs the views of the installed widgets of the top bar, one frame
//! each, whatever the number of screens. The bars never frame a view: they draw what
//! `berth-core` read of the lines given here.
//!
//! The window is there only while a widget needs it ([`life`]). It is made and removed on the
//! main thread, without the core lock.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use berth_core::core::BarError;
use berth_core::layout::WidgetKind;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::app::{publish_snapshot_later, Shared};
use crate::external::program::Programs;
use crate::windows::{after, later, native_handle};

mod life;
mod lines;

pub use lines::Given;

use life::{End, Life};
use lines::{Lines, Turn};

/// The window's label, which `capabilities/bar-host.json` names. Not `bar-host`, as its view is
/// called: it would get what the capabilities give to the bars, `bar-*`.
pub const LABEL: &str = "external-bar";

/// What the log says first.
const PREFIX: &str = "external widgets: bar";

/// The window's life and the lines on their way.
#[derive(Default)]
pub struct BarHost {
    life: Mutex<Life>,
    lines: Mutex<Lines>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn is_needed(app: &AppHandle) -> bool {
    !app.state::<Shared>().lock().bar_views().is_empty()
}

/// Makes the window if a widget of the bar needs it and it is not there. Main thread only.
/// It is removed by [`idle`]: a view that is stuck has to be ended first.
///
/// Nothing before [`super::start`], when no installed widget is known.
pub fn follow(app: &AppHandle) {
    let Some(host) = app.try_state::<BarHost>() else {
        return;
    };
    let needed = is_needed(app);
    let Some(number) = locked(&host.life).open(needed, Instant::now()) else {
        return;
    };
    if let Err(e) = create(app, number) {
        failed(app, number, &e.to_string());
    }
}

/// Opens the window, never shown: owned by the bars' hidden owner and given
/// `WS_EX_NOACTIVATE`, so it has no taskbar button and no Alt+Tab entry.
fn create(app: &AppHandle, number: u32) -> tauri::Result<()> {
    let owner = crate::bar::owner(app)?;
    let url = WebviewUrl::App("index.html?view=bar-host".into());
    let window = WebviewWindowBuilder::new(app, LABEL, url)
        .general_autofill_enabled(false)
        .initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)
        .title("Berth")
        .owner(&owner)?
        .decorations(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => api.prevent_close(),
        // Tauri has forgotten its label by now. Not another window from within the event.
        WindowEvent::Destroyed => {
            after(&handle, PREFIX, Duration::ZERO, move |app| {
                destroyed(app, number);
            });
        }
        _ => {}
    });
    berth_shell::set_no_activate(native_handle(&window)?, true);
    let app = app.clone();
    window.with_webview(move |view| {
        let gone = move || {
            // Not in WebView2's own call, which the window's end would pull away.
            after(&app, PREFIX, Duration::ZERO, move |app| {
                failed(app, number, "its page died");
            });
        };
        if let Err(e) = berth_shell::on_page_gone(&view.controller(), gone) {
            crate::log::line(&format!("{PREFIX}: its end will not be seen: {e}"));
        }
    })
}

/// The window `number` was not made, or its page died: its lines go, and another one comes a
/// little later. Main thread only.
fn failed(app: &AppHandle, number: u32, why: &str) {
    let failed = locked(&app.state::<BarHost>().life).failed(number, Instant::now());
    let Some(wait) = failed else {
        return;
    };
    crate::log::line(&format!("{PREFIX}: {why}, again in {} s", wait.as_secs()));
    remove(app, number);
    if app.state::<Shared>().lock().bar_views_gone() {
        publish_snapshot_later(app);
    }
    after(app, PREFIX, wait, follow);
}

/// Removes the window `number`. Another one comes once it is gone, if a widget needs it.
fn remove(app: &AppHandle, number: u32) {
    let destroyed = app.get_webview_window(LABEL).map(|one| one.destroy());
    match destroyed {
        // In case it never says that it is gone.
        Some(Ok(())) => after(app, PREFIX, life::CLOSING_LIMIT, follow),
        Some(Err(e)) => {
            crate::log::line(&format!("{PREFIX}: not removed: {e}"));
            gone(app, number);
        }
        None => gone(app, number),
    }
}

/// Windows says that the window `number` is gone. One that Berth did not remove would leave its
/// last lines in the bars for good.
fn destroyed(app: &AppHandle, number: u32) {
    let quitting = crate::lifecycle::is_quitting();
    let end = locked(&app.state::<BarHost>().life).destroyed(number, quitting);
    match end {
        End::Asked => follow(app),
        End::Lost => failed(app, number, "its window is gone"),
        End::Nothing => {}
    }
}

fn gone(app: &AppHandle, number: u32) {
    if locked(&app.state::<BarHost>().life).gone(number) {
        follow(app);
    }
}

/// The page has no frame left: the window goes, unless a widget needs it by now.
pub fn idle(app: &AppHandle) {
    later(app, PREFIX, |app| {
        let needed = is_needed(app);
        let goes = locked(&app.state::<BarHost>().life).idle(needed, Instant::now());
        if let Some(number) = goes {
            remove(app, number);
        }
    });
}

/// The view of `kind` gave a line: it goes to the core now or, when it comes too soon, in less
/// than a second if no other took its place.
pub fn give(app: &AppHandle, kind: WidgetKind, given: Given) {
    if !runs(app, &kind, given.revision, given.attempt) {
        return;
    }
    let turn = locked(&app.state::<BarHost>().lines).give(&kind, given, Instant::now());
    match turn {
        Turn::Now(given) => pass(app, &kind, &given),
        Turn::Kept => {}
        Turn::At(when) => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep_until(when.into()).await;
                let due = locked(&app.state::<BarHost>().lines).due(&kind, Instant::now());
                if let Some(given) = due {
                    pass(&app, &kind, &given);
                }
            });
        }
    }
}

fn runs(app: &AppHandle, kind: &WidgetKind, revision: u32, attempt: u32) -> bool {
    let shared = app.state::<Shared>();
    let core = shared.lock();
    core.is_bar_view(kind, revision, attempt)
}

/// Hands a line to the core, which refuses it if its view was replaced meanwhile.
fn pass(app: &AppHandle, kind: &WidgetKind, given: &Given) {
    let Given {
        revision,
        attempt,
        line,
    } = given;
    let set = {
        let shared = app.state::<Shared>();
        let mut core = shared.lock();
        core.set_bar_line(kind, *revision, *attempt, line)
    };
    match set {
        Ok(changed) => {
            told(app, kind, None);
            if changed {
                publish_snapshot_later(app);
            }
        }
        Err(BarError::Bad(bad)) => {
            told(
                app,
                kind,
                Some(&format!("« {} » n’est pas valide", bad.field)),
            );
        }
        Err(BarError::NotWanted) => {}
    }
}

/// The view of `kind` gave no line, for the reason `why`. The last good one stays.
pub fn bad(app: &AppHandle, kind: &WidgetKind, revision: u32, attempt: u32, why: &str) {
    if runs(app, kind, revision, attempt) {
        told(app, kind, Some(why));
    }
}

/// Logs what is `wrong` with a line of `kind`, once until a good one comes. Never the line.
fn told(app: &AppHandle, kind: &WidgetKind, wrong: Option<&str>) {
    let news = locked(&app.state::<BarHost>().lines).is_news(kind, wrong.is_none());
    if let Some(wrong) = wrong.filter(|_| news) {
        let programs = app.state::<Programs>();
        programs.note(kind.clone(), format!("barre : {wrong}"));
    }
}

/// The view that the bar runs for `kind`, if it answered since it was loaded.
pub fn running(app: &AppHandle, kind: &WidgetKind) -> Option<(u32, u32)> {
    app.state::<Shared>().lock().bar_running(kind)
}

/// The process of the `view` of `kind`, its revision and its attempt, was ended, whichever
/// window asked: the bar shows it, and the page takes its frame off.
pub fn stopped(app: &AppHandle, kind: &WidgetKind, view: (u32, u32)) {
    let changed = app
        .state::<Shared>()
        .lock()
        .bar_stopped(kind, view.0, view.1);
    if changed {
        publish_snapshot_later(app);
    }
}

/// Ends the process of the stuck `view` of `kind` in `window`, this module's. Also when another
/// view took its place: that one would be in the same stuck process, and is not taken for ended.
pub async fn stop(app: &AppHandle, window: &WebviewWindow, kind: &WidgetKind, view: (u32, u32)) {
    super::stop::stop_kind(window, kind.as_str(), "the bar").await;
    // Even when it resisted: that view is not asked again.
    stopped(app, kind, view);
}
