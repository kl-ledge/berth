use std::path::PathBuf;

use tempfile::TempDir;

use super::*;

const HOST: &str = "alpha-widget.localhost";

/// A widgets folder with `alpha`, whose files try to take the names of Berth's, and a
/// secret beside it.
fn root() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for (name, content) in [
        ("alpha/widget.json", "{}"),
        ("alpha/view.js", "view"),
        ("alpha/img/a.png", "png"),
        ("alpha/img/b c.svg", "svg"),
        ("alpha/notes.zzz", "?"),
        ("alpha/__berth/frame.html", "theirs"),
        ("alpha/__berth/frame.js", "theirs"),
        ("alpha/__berth/other.js", "theirs"),
        ("photos/view.js", "no manifest"),
        ("secret.txt", "secret"),
    ] {
        let path = root.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    root
}

/// Makes `link` lead to the folder `target`; a junction on Windows, which needs no right.
fn link_folder(target: PathBuf, link: PathBuf) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    assert!(std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .args([link, target])
        .output()
        .unwrap()
        .status
        .success());
}

fn kind_of(response: &Response<Vec<u8>>) -> &str {
    response.headers()[header::CONTENT_TYPE].to_str().unwrap()
}

/// Asserts that the answer is a 404 that says nothing.
fn assert_refused(root: &TempDir, host: &str, path: &str) {
    let response = respond(root.path(), host, path);
    assert_eq!(response.status(), StatusCode::NOT_FOUND, "{host} {path}");
    assert!(response.body().is_empty(), "{host} {path}");
}

#[test]
fn the_files_of_a_widget_are_served_with_their_types() {
    let root = root();
    for (path, kind, body) in [
        ("/view.js", "text/javascript; charset=utf-8", "view"),
        ("/img/a.png", "image/png", "png"),
        ("/img/b%20c.svg", "image/svg+xml", "svg"),
        ("/notes.zzz", "application/octet-stream", "?"),
    ] {
        let response = respond(root.path(), HOST, path);
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        assert_eq!(kind_of(&response), kind, "{path}");
        assert_eq!(response.body(), body.as_bytes(), "{path}");
    }
}

#[test]
fn berths_own_files_win_over_the_folder() {
    let root = root();
    for (name, kind) in [
        ("frame.js", "text/javascript; charset=utf-8"),
        ("frame.css", "text/css; charset=utf-8"),
        ("fade.css", "text/css; charset=utf-8"),
        ("bare.css", "text/css; charset=utf-8"),
        ("geist-latin-400-normal.woff2", "font/woff2"),
        ("geist-latin-500-normal.woff2", "font/woff2"),
        ("geist-latin-600-normal.woff2", "font/woff2"),
        ("geist-license.txt", "text/plain; charset=utf-8"),
    ] {
        let response = respond(root.path(), HOST, &format!("/__berth/{name}"));
        assert_eq!(response.status(), StatusCode::OK, "{name}");
        assert_eq!(kind_of(&response), kind, "{name}");
        assert_ne!(response.body(), b"theirs", "{name}");
    }
    for path in [
        "/__berth/frame.html",
        "/__berth/other.js",
        "/__BERTH/other.js",
        "/%5F_berth/other.js",
        "/__berth",
    ] {
        assert_refused(&root, HOST, path);
    }
}

#[test]
fn the_page_of_a_view_is_at_the_root_of_its_folder() {
    let root = root();
    let response = respond(root.path(), HOST, "/");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(kind_of(&response), "text/html; charset=utf-8");
    let page = str::from_utf8(response.body()).unwrap();
    // A relative address there leads to the widget's folder, as in the view's own HTML: what the
    // page itself loads says where it is.
    let own: Vec<&str> = page
        .split('"')
        .filter(|text| text.contains("frame.") || text.contains("bare."))
        .collect();
    assert_eq!(
        own,
        [
            "/__berth/frame.css",
            "/__berth/bare.css",
            "/__berth/frame.js"
        ]
    );
    for path in own {
        let response = respond(root.path(), HOST, path);
        assert_eq!(response.status(), StatusCode::OK, "{path}");
    }
}

#[test]
fn a_path_that_is_not_a_plain_file_of_the_folder_is_refused() {
    let root = root();
    for path in [
        "",
        "//",
        "/img",
        "/img/",
        "/absent.js",
        "/../secret.txt",
        "/..%2fsecret.txt",
        "/%2e%2e/secret.txt",
        "/img/../../secret.txt",
        "/..\\secret.txt",
        "/..%5csecret.txt",
        "/C:/Windows/win.ini",
        "/C%3A%5CWindows%5Cwin.ini",
        "/view.js:x",
        "/view.js::$DATA",
        "/view.js.",
        "/view.js%20",
        "/nul",
        "/con.js",
    ] {
        assert_refused(&root, HOST, path);
    }
}

#[test]
fn a_link_that_leaves_the_folder_is_refused() {
    let root = root();
    let alpha = root.path().join("alpha");
    link_folder(root.path().to_owned(), alpha.join("out"));
    assert_refused(&root, HOST, "/out/secret.txt");
    // A folder whose path only starts with the same letters is another folder.
    fs::create_dir(root.path().join("alpha2")).unwrap();
    fs::write(root.path().join("alpha2/secret.txt"), "secret").unwrap();
    link_folder(root.path().join("alpha2"), alpha.join("near"));
    assert_refused(&root, HOST, "/near/secret.txt");
    link_folder(alpha.join("img"), alpha.join("inside"));
    let inside = respond(root.path(), HOST, "/inside/a.png");
    assert_eq!(inside.status(), StatusCode::OK);
}

#[test]
fn a_host_that_is_not_an_installed_widget_is_refused() {
    let root = root();
    for host in [
        "",
        "localhost",
        "alpha",
        "alpha.localhost",
        "alpha-widget.localhost.",
        "alpha-widget.localhost.example",
        "x.alpha-widget.localhost",
        "Alpha-widget.localhost",
        "-widget.localhost",
        "..-widget.localhost",
        "beta-widget.localhost",
        "photos-widget.localhost",
        "nul-widget.localhost",
    ] {
        assert_refused(&root, host, "/view.js");
        assert_refused(&root, host, "/");
    }
}

#[test]
fn a_file_over_the_limit_is_refused() {
    let root = root();
    let file = File::create(root.path().join("alpha/large.png")).unwrap();
    file.set_len(MAX_FILE).unwrap();
    let response = respond(root.path(), HOST, "/large.png");
    assert_eq!(response.status(), StatusCode::OK);
    file.set_len(MAX_FILE + 1).unwrap();
    assert_refused(&root, HOST, "/large.png");
}

#[test]
fn every_answer_carries_the_policy() {
    let root = root();
    let own = "http://berth-widget.alpha-widget.localhost";
    let expected = format!(
        "default-src 'none'; script-src {own}; style-src 'unsafe-inline' {own}; \
         img-src {own} data:; font-src {own} data:; connect-src 'none'; frame-src 'none'; \
         form-action 'none'; base-uri 'none'; sandbox allow-scripts"
    );
    for (host, path) in [
        (HOST, "/view.js"),
        (HOST, "/img/a.png"),
        (HOST, "/"),
        (HOST, "/__berth/frame.js"),
        (HOST, "/absent.js"),
        (HOST, "/../secret.txt"),
        ("evil.example; script-src *", "/view.js"),
    ] {
        let response = respond(root.path(), host, path);
        let headers = response.headers();
        let policy = headers[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
        if host == HOST {
            assert_eq!(policy, expected, "{path}");
        } else {
            assert_eq!(policy, expected.replace("alpha", "none"));
        }
        assert_eq!(headers[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
        assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    }
}

#[test]
fn a_request_over_the_limit_is_refused_under_the_policy() {
    let root = root();
    let refused = refused(HOST);
    assert_eq!(refused.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert!(refused.body().is_empty());
    let served = respond(root.path(), HOST, "/absent.js");
    assert_eq!(refused.headers(), served.headers());
}

/// Every window is either given [`NO_WEBRTC`] or listed here because it frames no view. A new
/// window has to be thought about: a view that keeps WebRTC reaches the network.
#[test]
fn every_window_that_shows_a_view_takes_webrtc_away() {
    const FRAMES_NONE: [&str; 11] = [
        "bar/window.rs",
        "dock/window.rs",
        "gallery/window.rs",
        "grip/window.rs",
        "menu.rs",
        "panel/window.rs",
        "pill/window.rs",
        "preview/window.rs",
        "search/window.rs",
        "status_tip/window.rs",
        "windows/whats_new.rs",
    ];
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut folders, mut shows_views) = (vec![source.clone()], Vec::new());
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let name = path.strip_prefix(&source).unwrap().to_string_lossy();
            let name = name.replace('\\', "/");
            let text = std::fs::read_to_string(&path).unwrap();
            // Not this test, which names it too.
            if name.ends_with("tests.rs") || FRAMES_NONE.contains(&name.as_str()) {
                continue;
            }
            for made in text.split("WebviewWindowBuilder::new(").skip(1) {
                let made = made.split(".build()").next().unwrap();
                let script =
                    "initialization_script_for_all_frames(crate::external::serve::NO_WEBRTC)";
                assert!(
                    made.contains(script),
                    "{name} makes a window without NO_WEBRTC"
                );
                shows_views.push(name.clone());
            }
        }
    }
    shows_views.sort();
    assert_eq!(shows_views, SHOWS_VIEWS);
}

/// The windows that frame the view of an installed widget.
const SHOWS_VIEWS: [&str; 3] = ["external/bar_host.rs", "windows.rs", "windows/settings.rs"];
