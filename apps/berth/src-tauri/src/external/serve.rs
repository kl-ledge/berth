//! Serves the files of installed widgets to their sandboxed frames.
//!
//! The widgets are strangers' code: a request reaches plain files of the widget its host
//! names, Berth's own few files, and nothing else. Every answer, a refusal included, carries
//! the policy that keeps a view off the network (ADR 0022).

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use berth_core::external::{is_plain_name, plain_names};
use berth_core::layout::WidgetKind;
use tauri::http::{header, HeaderValue, Response, StatusCode};

use super::scan::MANIFEST;

/// The scheme views are served under; WebView2 sees it as `http://berth-widget.<host>`.
pub const SCHEME: &str = "berth-widget";

/// Takes WebRTC away from every frame below a window's own page, before any script of theirs: no
/// policy covers it, and it reaches the network from a sandboxed frame. For the windows that show
/// a view: a tile's, the settings and the bar's hidden one.
pub const NO_WEBRTC: &str = r#"if (window !== window.top) {
  for (const name of ["RTCPeerConnection", "webkitRTCPeerConnection"]) {
    Object.defineProperty(window, name, { value: undefined, writable: false, configurable: false });
  }
}"#;

/// Largest file served, in bytes.
const MAX_FILE: u64 = 10 * 1024 * 1024;

/// The page that hosts the view. It is at the root of the widget's address, where no file can
/// be, so that a relative address in the view's HTML leads to the widget's folder: a `<base>`
/// would need the policy to allow one.
const PAGE: &str = "/";

/// First name of the addresses of Berth's other files. The widget's folder never answers there.
const OWN: &str = "__berth";

const HTML: &str = "text/html; charset=utf-8";
const JS: &str = "text/javascript; charset=utf-8";
const CSS: &str = "text/css; charset=utf-8";
const WOFF2: &str = "font/woff2";

/// The address widget `id`'s files are served at, without a final slash.
pub fn origin(id: &str) -> String {
    format!("http://{SCHEME}.{id}-widget.localhost")
}

/// The policy of widget `id`'s files: its own address and nothing else.
fn policy(id: &str) -> String {
    let own = origin(id);
    format!(
        "default-src 'none'; script-src {own}; style-src 'unsafe-inline' {own}; \
         img-src {own} data:; font-src {own} data:; connect-src 'none'; frame-src 'none'; \
         form-action 'none'; base-uri 'none'; sandbox allow-scripts"
    )
}

/// Answers the request for `path` at `host`, `<id>-widget.localhost`, from the widgets
/// folder `root`. Whatever cannot be served is an empty 404.
pub fn respond(root: &Path, host: &str, path: &str) -> Response<Vec<u8>> {
    let id = widget_of(host);
    match id.as_ref().and_then(|id| find(root, id.as_str(), path)) {
        Some((kind, body)) => answer(id.as_ref(), StatusCode::OK, kind, body),
        None => answer(id.as_ref(), StatusCode::NOT_FOUND, HTML, Vec::new()),
    }
}

/// The answer to a request of `host` that could not be looked at, such as one too many.
pub fn refused(host: &str) -> Response<Vec<u8>> {
    let status = StatusCode::SERVICE_UNAVAILABLE;
    answer(widget_of(host).as_ref(), status, HTML, Vec::new())
}

/// The widget whose files `host` serves, installed or not.
pub fn widget_of(host: &str) -> Option<WidgetKind> {
    WidgetKind::parse(host.strip_suffix("-widget.localhost")?)
}

/// An answer to widget `id`, with the headers that every one carries.
fn answer(
    id: Option<&WidgetKind>,
    status: StatusCode,
    kind: &'static str,
    body: Vec<u8>,
) -> Response<Vec<u8>> {
    // Only a checked id is written in the policy.
    let policy = policy(id.map_or("none", WidgetKind::as_str));
    let mut response = Response::new(body);
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_str(&policy).expect("a policy is a header value"),
    );
    for (name, value) in [
        (header::CONTENT_TYPE, kind),
        // The frame's origin is opaque, so its modules and fonts are cross-origin requests.
        (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        // An author who saves a file sees it at the next load.
        (header::CACHE_CONTROL, "no-store"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    response
}

/// The type and bytes of `path` in the widget `id`, if it is one and may be served.
fn find(root: &Path, id: &str, path: &str) -> Option<(&'static str, Vec<u8>)> {
    let folder = root.join(id);
    if !is_plain_name(id) || !folder.join(MANIFEST).is_file() {
        return None;
    }
    if path == PAGE {
        return Some((HTML, include_bytes!("../../frame/frame.html").to_vec()));
    }
    let names = plain_names(path)?;
    // Windows reads names without case.
    if names.first()?.eq_ignore_ascii_case(OWN) {
        let (kind, bytes) = match names.as_slice() {
            [_, name] => own(name)?,
            _ => return None,
        };
        return Some((kind, bytes.to_vec()));
    }
    Some((type_of(names.last()?), read(&folder, &names)?))
}

/// Berth's own file `name`: the script, styles and font of the page that hosts the view.
fn own(name: &str) -> Option<(&'static str, &'static [u8])> {
    Some(match name {
        "frame.js" => (JS, include_bytes!("../../frame/frame.js")),
        "frame.css" => (CSS, include_bytes!("../../frame/frame.css")),
        // The very sheets of the tiles, so that a view fades as they do, down to « Sans fond ».
        "fade.css" => (CSS, include_bytes!("../../../src/styles/fade.css")),
        "bare.css" => (CSS, include_bytes!("../../../src/styles/bare.css")),
        "geist-latin-400-normal.woff2" => (
            WOFF2,
            include_bytes!("../../frame/geist-latin-400-normal.woff2"),
        ),
        "geist-latin-500-normal.woff2" => (
            WOFF2,
            include_bytes!("../../frame/geist-latin-500-normal.woff2"),
        ),
        "geist-latin-600-normal.woff2" => (
            WOFF2,
            include_bytes!("../../frame/geist-latin-600-normal.woff2"),
        ),
        // The font's licence asks to come with it.
        "geist-license.txt" => (
            "text/plain; charset=utf-8",
            include_bytes!("../../frame/geist-license.txt"),
        ),
        _ => return None,
    })
}

/// The bytes of the file `names` leads to in `folder`, unless it is too large or a link
/// takes it elsewhere.
fn read(folder: &Path, names: &[String]) -> Option<Vec<u8>> {
    let folder = fs::canonicalize(folder).ok()?;
    let path = fs::canonicalize(
        names
            .iter()
            .fold(folder.clone(), |path, name| path.join(name)),
    );
    let path = path.ok().filter(|path| path.starts_with(&folder))?;
    if !fs::metadata(&path).ok()?.is_file() {
        return None;
    }
    let file = File::open(&path).ok()?;
    if file.metadata().ok()?.len() > MAX_FILE {
        return None;
    }
    // Bounded again while reading: the file may grow meanwhile.
    let mut bytes = Vec::new();
    file.take(MAX_FILE + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= MAX_FILE).then_some(bytes)
}

/// The type of the file `name`, by its extension; `nosniff` makes it final.
fn type_of(name: &str) -> &'static str {
    let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
    match extension.to_ascii_lowercase().as_str() {
        "js" | "mjs" => JS,
        "css" => CSS,
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff2" => WOFF2,
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests;
