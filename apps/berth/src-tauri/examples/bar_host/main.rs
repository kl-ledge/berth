//! Measures what WebView2 does with a view in a window that is never shown, before the top
//! bar's hidden window is built on it (lot 4 of the widget surfaces, task 1).
//!
//! `bar_host <folder> <minutes> <views> [memory]`, started by `tools/win-test/trial/bar-host.ps1`. It is not
//! Berth: it has its own identifier, keeps its WebView2 data in `<folder>`, hence its own
//! browser process, and reads and writes nothing else. It shows no window and leaves the
//! mouse, the taskbar and the network alone. What it sees goes to `<folder>/notes.jsonl`.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use tauri::http::{header, Request, Response};
use tauri::{AppHandle, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const SCHEME: &str = "trial";
/// The first view's, the one that is frozen; the others are `essai2-widget`, `essai3-widget`.
const VIEW_ORIGIN: &str = "http://trial.essai-widget.localhost";

/// Policies of Berth's page, of a host document and of a view, as narrow as the plan has them.
const PAGE_POLICY: &str =
    "default-src 'none'; script-src 'self'; connect-src 'self'; frame-src 'self'";
const HOST_POLICY: &str =
    "default-src 'none'; script-src 'self'; frame-src http://trial.essai-widget.localhost";
const VIEW_POLICY: &str = "default-src 'none'; \
    script-src http://trial.essai-widget.localhost; sandbox allow-scripts";

const SETTLE: Duration = Duration::from_secs(30);
const SAMPLED: Duration = Duration::from_secs(20);
/// Longest wait for something the page has to say.
const PATIENCE: Duration = Duration::from_secs(90);
/// Pings sent from Rust, one a second.
const RUST_PINGS: u64 = 120;

/// What to measure.
struct Plan {
    /// How long the timers are watched.
    minutes: u64,
    /// Views of different widgets, each in its own host document.
    views: u32,
    /// Only the memory.
    memory: bool,
}

type Failure = Box<dyn std::error::Error + Send + Sync>;

/// The notes file, and who waits for the page's.
struct Notes {
    file: Mutex<File>,
    heard: Mutex<Sender<String>>,
}

impl Notes {
    /// Writes one line: what, when, and `value`.
    fn write(&self, what: &str, mut value: Value) {
        value["what"] = what.into();
        value["at"] = now_ms().into();
        let mut file = self.file.lock().expect("the notes");
        writeln!(file, "{value}").expect("a note is written");
    }

    /// A note posted by the page.
    fn posted(&self, body: &[u8]) {
        let Ok(value) = serde_json::from_slice::<Value>(body) else {
            return;
        };
        let what = value["what"].as_str().unwrap_or("?").to_owned();
        self.write(&what, value);
        let _ = self.heard.lock().expect("the listener").send(what);
    }
}

fn now_ms() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |t| u64::try_from(t.as_millis()).unwrap_or(u64::MAX))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().expect("a folder"));
    let plan = Plan {
        minutes: args.next().map_or(12, |m| m.parse().expect("minutes")),
        views: args.next().map_or(1, |v| v.parse().expect("views")),
        memory: args.next().is_some_and(|m| m == "memory"),
    };
    let file = OpenOptions::new()
        .create_new(true)
        .append(true)
        .open(folder.join("notes.jsonl"))
        .expect("a new notes file in the folder");
    let (heard, listener) = channel();
    let notes: &'static Notes = Box::leak(Box::new(Notes {
        file: Mutex::new(file),
        heard: Mutex::new(heard),
    }));

    let mut context = tauri::generate_context!();
    // Nothing of Berth's: its identifier names its single instance and its folders.
    context.config_mut().identifier = "dev.berth.trial.bar-host".into();
    tauri::Builder::default()
        .register_uri_scheme_protocol(SCHEME, move |_, request| answer(notes, &request))
        .setup(move |app| {
            let app = app.handle().clone();
            std::thread::spawn(move || {
                let failed = measure(&app, notes, &listener, &folder, &plan).err();
                let error = failed.map(|e| e.to_string());
                notes.write("end", json!({ "error": error }));
                app.exit(i32::from(error.is_some()));
            });
            Ok(())
        })
        .run(context)
        .expect("the trial runs");
}

/// Serves the trial's own documents, and takes the notes of its page.
fn answer(notes: &Notes, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    const HTML: &str = "text/html; charset=utf-8";
    const JS: &str = "text/javascript; charset=utf-8";
    let host = request.uri().host().unwrap_or_default();
    // Which widget: the host document says it in its query, the view in its address.
    let widget = match request.uri().query().and_then(|q| q.strip_prefix("n=")) {
        Some(n) => format!("essai{n}-widget"),
        None => host.trim_end_matches(".localhost").to_owned(),
    };
    let widget = if widget.ends_with("-widget") {
        widget.as_str()
    } else {
        "essai-widget"
    };
    let (kind, policy, body): (_, _, &[u8]) = match (host, request.uri().path()) {
        ("host.localhost", "/note") => {
            notes.posted(request.body());
            (HTML, PAGE_POLICY, b"")
        }
        ("host.localhost", "/") => (HTML, PAGE_POLICY, include_bytes!("page.html")),
        ("host.localhost", "/page.js") => (JS, PAGE_POLICY, include_bytes!("page.js")),
        ("host.localhost", "/host") => (HTML, HOST_POLICY, include_bytes!("host.html")),
        ("host.localhost", "/host.js") => (JS, HOST_POLICY, include_bytes!("host.js")),
        (host, "/") if host.ends_with("-widget.localhost") => {
            (HTML, VIEW_POLICY, include_bytes!("view.html"))
        }
        (host, "/view.js") if host.ends_with("-widget.localhost") => {
            (JS, VIEW_POLICY, include_bytes!("view.js"))
        }
        (_, "/ticks.js") => (JS, PAGE_POLICY, include_bytes!("ticks.js")),
        _ => (HTML, PAGE_POLICY, b"<!doctype html>"),
    };
    Response::builder()
        .header(header::CONTENT_TYPE, kind)
        .header(
            header::CONTENT_SECURITY_POLICY,
            policy.replace("essai-widget", widget),
        )
        .body(body.to_vec())
        .expect("an answer")
}

fn measure(
    app: &AppHandle,
    notes: &'static Notes,
    listener: &Receiver<String>,
    folder: &Path,
    plan: &Plan,
) -> Result<(), Failure> {
    notes.write("start", json!({ "webview2": tauri::webview_version()? }));
    // Berth always has a window: the browser's own processes are not the hidden window's cost.
    let blank = hidden(app, folder, "blank", "trial://blank.localhost/")?;
    sleep(SETTLE);
    sampled(notes, "before");

    let window = hidden(
        app,
        folder,
        "bar-host",
        &format!("trial://host.localhost/?views={}", plan.views),
    )?;
    let begun = Instant::now();
    wait_for(listener, "loaded").map_err(|_| "the frame does not run in a hidden window")?;
    let loaded = begun.elapsed().as_millis();
    let shown = window.is_visible()? || blank.is_visible()?;
    notes.write(
        "window",
        json!({ "visible": shown, "loadedInMs": u64::try_from(loaded)? }),
    );
    sleep(SETTLE);
    sampled(notes, "after");
    if plan.memory {
        return less_memory(&window, notes).map(drop);
    }
    sleep(Duration::from_secs(plan.minutes * 60).saturating_sub(begun.elapsed()));
    report(&window, listener, "ticks")?;

    // What the plan falls back on if the timers are slowed down.
    for n in 0..RUST_PINGS {
        window.eval(format!("trial.ping({n}, {})", now_ms()))?;
        sleep(Duration::from_secs(1));
    }
    report(&window, listener, "rust-pings")?;

    // Whether less memory is asked for at a price: the timers are looked at again.
    if less_memory(&window, notes)? {
        sleep(SETTLE);
        report(&window, listener, "low-memory")?;
        low_memory(&window, false)??;
    }

    window.eval("trial.freeze()")?;
    sleep(Duration::from_secs(5));
    report(&window, listener, "frozen")?;
    let stopped = stop(&window)?;
    notes.write("stop", stopped);
    sleep(Duration::from_secs(5));
    report(&window, listener, "stopped")
}

/// A window built as Berth's hidden ones, and never shown.
fn hidden(
    app: &AppHandle,
    folder: &Path,
    label: &str,
    url: &str,
) -> Result<WebviewWindow, Failure> {
    let url = WebviewUrl::CustomProtocol(url.parse()?);
    let window = WebviewWindowBuilder::new(app, label, url)
        .data_directory(folder.join("webview2"))
        .title("Berth trial")
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    Ok(window)
}

/// Marks a stretch of time during which the script reads the memory.
fn sampled(notes: &Notes, what: &str) {
    notes.write(
        "memory",
        json!({ "sample": what, "ms": SAMPLED.as_millis() as u64 }),
    );
    sleep(SAMPLED);
}

fn report(window: &WebviewWindow, listener: &Receiver<String>, label: &str) -> Result<(), Failure> {
    window.eval(format!("trial.report({})", json!(label)))?;
    wait_for(listener, label)
}

/// Waits until the page posts the note `what`.
fn wait_for(listener: &Receiver<String>, what: &str) -> Result<(), Failure> {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let heard = listener.recv_timeout(left);
        if heard.map_err(|_| format!("the page did not say « {what} »"))? == what {
            return Ok(());
        }
    }
}

/// Asks for less memory and marks the time to read it; returns whether WebView2 accepted.
fn less_memory(window: &WebviewWindow, notes: &Notes) -> Result<bool, Failure> {
    if let Err(e) = low_memory(window, true)? {
        notes.write("no-low-memory", json!({ "error": e.to_string() }));
        return Ok(false);
    }
    sleep(SETTLE);
    sampled(notes, "low");
    Ok(true)
}

/// Asks WebView2 for less memory, or not any more; the inner result is its answer.
fn low_memory(window: &WebviewWindow, low: bool) -> Result<std::io::Result<()>, Failure> {
    let (done, answer) = channel();
    window.with_webview(move |view| {
        let _ = done.send(berth_shell::set_low_memory(&view.controller(), low));
    })?;
    Ok(answer.recv_timeout(PATIENCE)?)
}

/// Ends the process of the frozen view, as Berth does.
fn stop(window: &WebviewWindow) -> Result<Value, Failure> {
    let (done, answer) = channel();
    window.with_webview(move |view| {
        let refused = done.clone();
        let tell = move |stopped| {
            let _ = done.send(stopped);
        };
        if let Err(e) = berth_shell::stop_frame_process(&view.controller(), VIEW_ORIGIN, tell) {
            let _ = refused.send(Err(e));
        }
    })?;
    let stopped = answer.recv_timeout(PATIENCE)??;
    let failures: Vec<_> = stopped.failures.iter().map(ToString::to_string).collect();
    Ok(json!({ "gone": stopped.gone, "spared": stopped.spared, "failures": failures }))
}
