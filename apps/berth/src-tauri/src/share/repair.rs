//! What Berth does when a renderer ends or freezes ([`berth_core::renderer`] decides).
//!
//! A page that ended is loaded again in its window, which stays where it is: the strip of the
//! bar does not move. When the browser itself is gone nothing of the windows is left to use:
//! Berth starts again, which is how it knows to make them all, and tells the new one how many
//! failures there were.

use std::time::{Duration, Instant, SystemTime};

use berth_core::renderer::{Repair, Sharing};
use berth_shell::Gone;
use tauri::plugin::TauriPlugin;
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, Webview, Wry};

use super::{open, open_alone, with, HOST, LONE, PREFIX};
use crate::lifecycle::is_quitting;
use crate::startup::Windows;
use crate::windows::{after, later};

/// Lets the windows of one failure all say so, and WebView2 settle.
const SETTLE: Duration = Duration::from_millis(200);

/// Between two questions to the hidden page.
const BEAT: Duration = Duration::from_secs(1);

/// Watches every window's page, from its making.
pub fn plugin() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("berth-windows")
        .on_webview_ready(|view| {
            let label = view.label().to_owned();
            if let Err(e) = follow(&view) {
                crate::log::line(&format!("{PREFIX}: {label}: {e}"));
            }
        })
        .on_page_load(|view, load| {
            // An empty window says it too, before its page.
            if load.event() == PageLoadEvent::Finished && load.url().scheme() != "about" {
                with(|share| share.tickets.arrived(view.label()));
            }
        })
        .build()
}

fn follow(view: &Webview) -> tauri::Result<()> {
    let app = view.app_handle().clone();
    let label = view.label().to_owned();
    view.with_webview(move |view| {
        let controller = view.controller();
        if let Err(e) = berth_shell::hide_error_page(&controller) {
            crate::log::line(&format!("{PREFIX}: {label}: error page left: {e}"));
        }
        let named = label.clone();
        let gone = move |gone| {
            // Not in WebView2's own call: `later` alone runs at once on this thread.
            let label = label.clone();
            after(&app, PREFIX, Duration::ZERO, move |app| {
                ended(app, &label, gone)
            });
        };
        if let Err(e) = berth_shell::on_page_gone(&controller, gone) {
            crate::log::line(&format!("{PREFIX}: {named}: its end will not be seen: {e}"));
        }
    })
}

/// The window `label` says that the process of its page ended, or the browser.
fn ended(app: &AppHandle, label: &str, gone: Gone) {
    if is_quitting() {
        return;
    }
    let browser = gone == Gone::Browser;
    let repair = with(|share| {
        let shared = label == HOST || share.tickets.is_served(label);
        (shared || browser).then(|| share.renderer.failed(browser, Instant::now()))
    })
    .flatten();
    match repair {
        Some(repair) => {
            if repair != Repair::Nothing {
                crate::log::line(&format!("{PREFIX}: {label}: {gone:?} ended, {repair:?}"));
            }
            apply(app, repair);
        }
        None if !browser => lone(app, label),
        None => {}
    }
}

/// The page of `label`, which has a renderer of its own, ended: it is loaded again, unless it
/// only fails.
fn lone(app: &AppHandle, label: &str) {
    let again = LONE.with_borrow_mut(|lone| {
        let page = lone.entry(label.to_owned()).or_default();
        page.failed(Instant::now())
    });
    let what = if again { "loaded again" } else { "left so" };
    crate::log::line(&format!("{PREFIX}: {label}: its page ended, {what}"));
    if again {
        let label = label.to_owned();
        after(app, PREFIX, SETTLE, move |app| reload(app, &label));
    }
}

fn apply(app: &AppHandle, repair: Repair) {
    match repair {
        Repair::Nothing => {}
        // A window that was opening is of no more use, and only a new start makes them all again.
        Repair::Reload if with(|share| share.tickets.any_opening()) == Some(true) => again(app),
        Repair::Reload => {
            with(|share| share.ready = false);
            after(app, PREFIX, SETTLE, bring_back);
        }
        Repair::Rebuild => again(app),
        Repair::Separate => separate(app),
        Repair::Quit => crate::lifecycle::exit(app),
    }
}

/// Loads the hidden page again; the others follow once it is there ([`super::loaded`]).
fn bring_back(app: &AppHandle) {
    if is_quitting() {
        return;
    }
    // What they showed is gone, and what they would show again is out of date.
    crate::menu::close(app);
    crate::panel::close(app, crate::bar::Choice::Dismiss);
    crate::search::window::hide(app);
    crate::preview::dismiss(app);
    crate::status_tip::dismiss(app);
    crate::pill::dismiss(app);
    crate::grip::hide(app);
    reload(app, HOST);
}

/// Loads again the pages that the shared renderer had. None before the first failure.
pub(super) fn reload_served(app: &AppHandle) {
    let labels: Vec<String> = app.webview_windows().into_keys().collect();
    let served = with(|share| {
        let ours = |label: &String| share.tickets.is_served(label);
        labels.into_iter().filter(ours).collect::<Vec<_>>()
    });
    let served = served.unwrap_or_default();
    if served.is_empty() {
        return;
    }
    for label in &served {
        reload(app, label);
    }
    crate::log::line(&format!("{PREFIX}: {} brought back", served.len()));
}

/// The windows that the hidden page did not ask for in time load their page alone; when no page
/// ever came, WebView2 no longer shares, and neither does Berth. One that it was given and that
/// stays empty is a failure.
fn hurry(app: &AppHandle) {
    let windows = app.webview_windows();
    let late = with(|share| {
        let late = share.tickets.beat(|label| windows.contains_key(label));
        let any = late.opening || !late.waiting.is_empty();
        let repair = if any && !share.tickets.any_served() {
            share.renderer.give_up();
            Repair::Separate
        } else if late.opening {
            share.renderer.failed(true, Instant::now())
        } else {
            Repair::Nothing
        };
        (late, repair)
    });
    let Some((late, repair)) = late else {
        return;
    };
    for ticket in &late.waiting {
        crate::log::line(&format!("{PREFIX}: {} loads its page alone", ticket.label));
        if let Some(window) = windows.get(&ticket.label) {
            open_alone(window, ticket);
        }
    }
    if repair != Repair::Nothing {
        crate::log::line(&format!("{PREFIX}: pages did not come, {repair:?}"));
        apply(app, repair);
    }
}

fn reload(app: &AppHandle, label: &str) {
    let done = app.get_webview_window(label).map(|window| window.reload());
    if let Some(Err(e)) = done {
        crate::log::line(&format!("{PREFIX}: {label} not loaded again: {e}"));
    }
}

/// Each window gets its own renderer: at once when none has a page yet, else by starting again,
/// since pages that shared a renderer keep sharing it.
fn separate(app: &AppHandle) {
    let waiting = with(|share| {
        let tickets = &share.tickets;
        (!tickets.any_served() && !tickets.any_opening()).then(|| tickets.waiting())
    });
    let Some(Some(waiting)) = waiting else {
        again(app);
        return;
    };
    crate::log::line(&format!("{PREFIX}: nothing shared, a renderer each"));
    for ticket in waiting {
        open(app, ticket.number, 0);
    }
    if let Some(host) = app.get_webview_window(HOST) {
        let _ = host.destroy();
    }
}

/// Starts Berth again, as sharing or not as the failures say.
fn again(app: &AppHandle) {
    // The browser may end before Windows tells Berth that the session does.
    if berth_shell::session_is_ending() {
        crate::log::line(&format!("{PREFIX}: the session ends, nothing repaired"));
        return;
    }
    let windows = with(|share| {
        let failures = share.renderer.failures();
        match share.renderer.sharing() {
            Sharing::Shared => Windows::Shared { failures },
            // Those that ended the sharing are not the browser's alone.
            Sharing::Separate if share.environment.is_some() => Windows::Separate { failures: 0 },
            Sharing::Separate => Windows::Separate { failures },
        }
    });
    if let Some(windows) = windows {
        crate::log::line(&format!("{PREFIX}: Berth starts again, {windows:?}"));
        crate::lifecycle::start_again(app, &windows.to_arg(SystemTime::now()));
    }
}

/// Asks the hidden page each second whether it still answers, as long as it is shared.
pub(super) fn watch(app: &AppHandle) {
    let app = app.clone();
    let (more, goes_on) = std::sync::mpsc::channel::<()>();
    let spawned = std::thread::Builder::new()
        .name("window-beat".into())
        .spawn(move || loop {
            std::thread::sleep(BEAT);
            let more = more.clone();
            later(&app, PREFIX, move |app| {
                if beat(app) {
                    let _ = more.send(());
                }
            });
            // Waits for the main thread, so that beats never pile up; ends with the sharing.
            if goes_on.recv_timeout(Duration::from_secs(3600)).is_err() {
                return;
            }
        });
    if let Err(e) = spawned {
        crate::log::line(&format!("{PREFIX}: a frozen page will not be seen: {e}"));
    }
}

/// One second went by. Returns whether to go on.
fn beat(app: &AppHandle) -> bool {
    if is_quitting() {
        return false;
    }
    let ticked = with(|share| {
        let ready = share.ready;
        let repair = share.renderer.tick(Instant::now());
        (repair, ready, share.renderer.sharing())
    });
    let Some((repair, ready, sharing)) = ticked else {
        return false;
    };
    match repair {
        Repair::Nothing if ready => {
            question(app);
            hurry(app);
        }
        Repair::Nothing => {}
        Repair::Reload => {
            crate::log::line(&format!("{PREFIX}: the shared page no longer answers"));
            thaw(app);
        }
        other => {
            crate::log::line(&format!(
                "{PREFIX}: the hidden page did not load, {other:?}"
            ));
            apply(app, other);
        }
    }
    sharing == Sharing::Shared
}

/// Only a page that still runs gives the answer.
fn question(app: &AppHandle) {
    let Some(host) = app.get_webview_window(HOST) else {
        return;
    };
    let asked = host.eval_with_callback("1", |answer| {
        if answer == "1" {
            // On the main thread, as every answer of WebView2.
            with(|share| share.renderer.answered(Instant::now()));
        }
    });
    if let Err(e) = asked {
        crate::log::line(&format!("{PREFIX}: not asked: {e}"));
    }
}

/// A frozen renderer does not load a page again: its process is ended first.
fn thaw(app: &AppHandle) {
    let Some(host) = app.get_webview_window(HOST) else {
        return;
    };
    let posted = app.clone();
    let asked = host.with_webview(move |view| {
        let handle = posted.clone();
        let done = move |ended: std::io::Result<berth_shell::Stopped>| {
            crate::log::line(&match ended {
                Ok(ended) => format!("{PREFIX}: {} frozen process ended", ended.gone),
                Err(e) => format!("{PREFIX}: frozen process not ended: {e}"),
            });
            later(&handle, PREFIX, |app| apply(app, Repair::Reload));
        };
        if let Err(e) = berth_shell::stop_page_process(&view.controller(), done) {
            crate::log::line(&format!("{PREFIX}: no list of processes: {e}"));
            apply(&posted, Repair::Reload);
        }
    });
    if let Err(e) = asked {
        crate::log::line(&format!("{PREFIX}: {e}"));
    }
}
