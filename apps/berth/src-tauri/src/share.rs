//! How Berth makes its windows: the light ones share one renderer process, which each used to
//! have of its own (ADR 0025).
//!
//! WebView2 gives windows one renderer when a page of theirs opened the others. So a hidden
//! page is made first; [`builder`] makes an empty window in its environment, and once Tauri
//! knows it the hidden page asks for a new window, which WebView2 is told is that one. A
//! ticket in the address says which ([`tickets`]). The heavy windows, seldom open, and
//! those that frame an installed widget keep a renderer of their own ([`builder_apart`]).
//!
//! What happens when a renderer ends or freezes is in [`repair`]. Everything here is on the
//! main thread.
//!
//! [`tickets`]: berth_core::renderer::tickets

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use berth_core::renderer::tickets::{number_in, Ticket, Tickets};
use berth_core::renderer::{Lone, Renderer, Sharing};
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{
    AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent, Wry,
};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment;

use crate::startup::Windows;
use crate::windows::{after, later};

mod repair;
pub use repair::plugin;

/// The hidden page's window. No capability names it: it may ask nothing of Berth.
const HOST: &str = "share-host";

/// What the log says first.
const PREFIX: &str = "windows";

/// Between two looks for a window that Tauri does not know yet.
const LOOK: Duration = Duration::from_millis(50);

/// How many looks: five seconds.
const LOOKS: u32 = 100;

/// Set, a debug build behaves as if the hidden page never loaded: for the trials.
const NO_HOST_VAR: &str = "BERTH_BENCH_NO_HOST";

/// Set, a debug build behaves as if WebView2 no longer gave the hidden page its windows.
const NO_OPEN_VAR: &str = "BERTH_BENCH_NO_OPEN";

type Builder<'a> = WebviewWindowBuilder<'a, Wry, AppHandle>;

/// The hidden page and the windows it opens.
struct Share {
    /// `None` when no window is to share.
    environment: Option<ICoreWebView2Environment>,
    /// Where Berth's pages are.
    root: Url,
    renderer: Renderer,
    /// Whether the hidden page can be asked for a window.
    ready: bool,
    tickets: Tickets,
}

thread_local! {
    /// `None` before [`start`].
    static SHARE: RefCell<Option<Share>> = const { RefCell::new(None) };
    /// The failures of the pages that have a renderer of their own, by window.
    static LONE: RefCell<HashMap<String, Lone>> = RefCell::default();
}

/// Whether a trial asks a debug build for the failure `var`.
fn trial(var: &str) -> bool {
    cfg!(debug_assertions) && std::env::var_os(var).is_some()
}

/// Runs `f` on the share, if there is one. Not to be nested, nor held over a call on a window.
fn with<T>(f: impl FnOnce(&mut Share) -> T) -> Option<T> {
    SHARE.with_borrow_mut(|share| share.as_mut().map(f))
}

/// Makes the hidden page, before any other window, unless `windows` says that this start is to
/// do without. Without it, each window has its own renderer.
pub fn start(app: &AppHandle, windows: Windows) {
    let (environment, failures) = match windows {
        Windows::Shared { failures } => {
            let made = host(app);
            if let Err(e) = &made {
                crate::log::line(&format!("{PREFIX}: not shared: {e}"));
            }
            (made.ok(), failures)
        }
        Windows::Separate { failures } => {
            crate::log::line(&format!("{PREFIX}: a renderer each, until the next start"));
            (None, failures)
        }
    };
    let shared = environment.is_some();
    let mut renderer = Renderer::resumed(failures, Instant::now());
    if !shared {
        renderer.give_up();
    }
    SHARE.set(Some(Share {
        environment,
        root: root(app),
        renderer,
        ready: false,
        tickets: Tickets::default(),
    }));
    if shared {
        repair::watch(app);
    }
}

/// Where Berth's pages are, as Tauri serves them to a window (`WebviewUrl::App`).
fn root(app: &AppHandle) -> Url {
    let served = app.config().build.dev_url.clone();
    served.filter(|_| tauri::is_dev()).unwrap_or_else(|| {
        "http://tauri.localhost/"
            .parse()
            .expect("a constant address")
    })
}

/// Makes the hidden window. Returns the environment its windows need.
fn host(app: &AppHandle) -> tauri::Result<ICoreWebView2Environment> {
    let owner = app.clone();
    let window = builder_apart(app, HOST, WebviewUrl::App("host.html".into()))
        .title("Berth")
        .decorations(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .on_page_load(|window, load| {
            if load.event() == PageLoadEvent::Finished {
                later(window.app_handle(), PREFIX, loaded);
            }
        })
        .on_new_window(move |url, _| match opened(&owner, &url) {
            Some(window) => NewWindowResponse::Create { window },
            None => NewWindowResponse::Deny,
        })
        .build()?;
    // Only Berth closes it: every light window would freeze with it.
    window.on_window_event(|event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
        }
    });
    let (tell, told) = std::sync::mpsc::channel();
    window.with_webview(move |view| {
        let _ = tell.send(Taken(view.environment()));
    })?;
    // Run at once on the main thread, where this is; never waited for.
    let Taken(environment) = told
        .try_recv()
        .map_err(|_| std::io::Error::other("the hidden page gave no environment"))?;
    Ok(environment)
}

/// Goes from the main thread to itself, through a closure that Tauri wants `Send`.
struct Taken(ICoreWebView2Environment);

// SAFETY: made and read on the main thread alone, as `host` says: `try_recv` finds it only if
// the closure already ran, in `with_webview` itself.
unsafe impl Send for Taken {}

/// The hidden page is there, for the first time or again.
fn loaded(app: &AppHandle) {
    if trial(NO_HOST_VAR) {
        return;
    }
    let waiting = with(|share| {
        share.ready = true;
        share.renderer.loaded(Instant::now());
        share.tickets.waiting()
    });
    repair::reload_served(app);
    for ticket in waiting.unwrap_or_default() {
        open(app, ticket.number, 0);
    }
}

/// The hidden page asks for the window at `url`: the one whose ticket it carries, once.
fn opened(app: &AppHandle, url: &Url) -> Option<WebviewWindow> {
    if trial(NO_OPEN_VAR) {
        return None;
    }
    let number = number_in(url.query_pairs())?;
    let label = with(|share| share.tickets.waiting_for(number).map(|t| t.label.clone()))??;
    let window = app.get_webview_window(&label)?;
    with(|share| share.tickets.take(number));
    Some(window)
}

/// Has the hidden page open the page of ticket `number`, once it can and Tauri knows the
/// window: building one lets other messages through, this one among them.
fn open(app: &AppHandle, number: u64, looks: u32) {
    let asked = with(|share| {
        let ticket = share.tickets.waiting_for(number)?.clone();
        let alone = share.renderer.sharing() == Sharing::Separate;
        (share.ready || alone).then_some((ticket, alone))
    });
    let Some(Some((ticket, alone))) = asked else {
        // Given up, or asked again by `loaded`.
        return;
    };
    let Some(window) = app.get_webview_window(&ticket.label) else {
        if looks < LOOKS {
            after(app, PREFIX, LOOK, move |app| open(app, number, looks + 1));
        } else {
            with(|share| share.tickets.give_up(number));
            crate::log::line(&format!("{PREFIX}: {} never came", ticket.label));
        }
        return;
    };
    if alone {
        with(|share| share.tickets.give_up(number));
        open_alone(&window, &ticket);
        return;
    }
    // Counted even when it fails: the window then loads its page alone, a little later.
    with(|share| share.tickets.asked(number));
    if let Err(e) = ask(app, &ticket) {
        crate::log::line(&format!("{PREFIX}: {} not asked for: {e}", ticket.label));
    }
}

/// Has `window` load the page of `ticket` itself, without the hidden page.
fn open_alone(window: &WebviewWindow, ticket: &Ticket) {
    let Some(root) = with(|share| share.root.clone()) else {
        return;
    };
    let url = root.join(&ticket.path).map_err(|e| e.to_string());
    let done = url.and_then(|url| window.navigate(url).map_err(|e| e.to_string()));
    if let Err(e) = done {
        crate::log::line(&format!("{PREFIX}: {} not opened: {e}", ticket.label));
    }
}

/// Asks the hidden page for the window of `ticket`. The new page is not told who opened it: a
/// widget's frame would see it too.
fn ask(app: &AppHandle, ticket: &Ticket) -> Result<(), String> {
    let host = app.get_webview_window(HOST).ok_or("no hidden page")?;
    let url = serde_json::to_string(&ticket.address()).map_err(|e| e.to_string())?;
    host.eval(format!(
        "{{ const page = window.open({url}, '_blank', 'popup'); if (page) page.opener = null; }}"
    ))
    .map_err(|e| e.to_string())
}

/// A window whose page runs in the shared renderer, or in its own when nothing is shared. Its
/// page starts to load a moment after the window is built.
pub fn builder<'a>(app: &'a AppHandle, label: impl Into<String>, url: WebviewUrl) -> Builder<'a> {
    let label = label.into();
    let WebviewUrl::App(path) = &url else {
        return builder_apart(app, label, url);
    };
    let path = path.to_string_lossy().into_owned();
    let asked = with(|share| {
        let environment = share.environment.clone()?;
        (share.renderer.sharing() == Sharing::Shared)
            .then(|| (share.tickets.ask(&*label, path), environment))
    });
    let Some(Some((number, environment))) = asked else {
        return builder_apart(app, label, url);
    };
    later(app, PREFIX, move |app| open(app, number, 0));
    let blank = WebviewUrl::External("about:blank".parse().expect("a constant address"));
    builder_apart(app, label, blank).with_environment(environment)
}

/// A window with a renderer of its own: for a page that is heavy and seldom open, and for every
/// page that frames an installed widget. In a window given to the hidden page, WebView2 does not
/// ask Berth for the files of a frame of another site: it looks for them on the network.
pub fn builder_apart<'a>(
    app: &'a AppHandle,
    label: impl Into<String>,
    url: WebviewUrl,
) -> Builder<'a> {
    WebviewWindowBuilder::new(app, label, url)
        .general_autofill_enabled(false)
        .initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    /// Every window has `NO_WEBRTC`, even one that frames no view today: a view that keeps
    /// WebRTC reaches the network, and nothing shows that the script is missing. And one made
    /// apart by mistake costs the memory of a renderer.
    #[test]
    fn no_window_is_made_elsewhere() {
        let mut folders = vec![PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
        let made = ["WebviewWindowBuilder", "::new("].concat();
        let source = include_str!("share.rs");
        let maker = &source[source.find("pub fn builder_apart").unwrap()..];
        let maker = &maker[..maker.find("\n}").unwrap()];
        assert!(maker.contains("_for_all_frames(crate::external::serve::NO_WEBRTC)"));
        let (mut here, mut elsewhere) = (0, Vec::new());
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                let count = std::fs::read_to_string(&path)
                    .unwrap()
                    .matches(&made)
                    .count();
                if path.ends_with("src/share.rs") {
                    here += count;
                } else if count > 0 {
                    elsewhere.push(path);
                }
            }
        }
        assert_eq!(here, 1, "builder_apart alone");
        assert!(elsewhere.is_empty(), "windows made in {elsewhere:?}");
    }
}
