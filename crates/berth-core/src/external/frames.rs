//! Which renderer processes hold nothing but one widget's view, and may be ended.
//!
//! WebView2 names processes by their id, which Windows may give to another one meanwhile:
//! [`is_the_one_listed`] tells them apart, on the process once open.

/// Whether every frame of a process belongs to the widget served at `origin`; `false` for a
/// process without a frame, of which nothing is known.
///
/// Each frame is given as the addresses of its documents, its own first, then its parents'.
/// One below a document of the widget is the widget's too, whatever its own address: a view
/// can open `about:blank` or `srcdoc` frames, and must not be spared for it. Berth's pages
/// are never below a view.
pub fn only_of(origin: &str, frames: &[Vec<String>]) -> bool {
    let is_widget_s = |frame: &Vec<String>| frame.iter().any(|source| is_at(origin, source));
    !frames.is_empty() && frames.iter().all(is_widget_s)
}

/// Whether one of `frames`, given as to [`only_of`], is in the page at `page`. The tiles of a
/// widget share its process while it lives, not after one of them had it ended: the view another
/// tile loaded again since is not this page's to end.
pub fn some_in(page: &str, frames: &[Vec<String>]) -> bool {
    let top = |frame: &Vec<String>| frame.last().is_some_and(|source| source == page);
    frames.iter().any(top)
}

/// Whether the process of `frames`, given as to [`only_of`], runs the page at `page` itself, and
/// not only a frame of it.
pub fn runs(page: &str, frames: &[Vec<String>]) -> bool {
    frames
        .iter()
        .any(|frame| matches!(&frame[..], [source] if source == page))
}

/// Whether the address `source` is at `origin` (scheme and host, without a final slash).
fn is_at(origin: &str, source: &str) -> bool {
    source
        .strip_prefix(origin)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Whether a process just opened by its id is the one a list named: its executable `path`
/// ends with the file name `image`, and it was `created` before the list was `asked` for
/// (both in one unit, on one clock).
///
/// A process that took over the id of a listed one was created after the list. One created in
/// the very instant of the question is refused too.
pub fn is_the_one_listed(image: &str, path: &str, created: u64, asked: u64) -> bool {
    let name = path.rsplit('\\').next().unwrap_or_default();
    name.eq_ignore_ascii_case(image) && created < asked
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: &str = "http://berth-widget.demo-widget.localhost";
    const VIEW: &str = "http://berth-widget.demo-widget.localhost/";
    const TILE: &str = "http://tauri.localhost/index.html?view=widget&id=3";

    fn frame(sources: &[&str]) -> Vec<String> {
        sources.iter().map(|&source| source.to_owned()).collect()
    }

    #[test]
    fn a_page_runs_in_its_own_process_not_in_its_views() {
        assert!(runs(TILE, &[frame(&[VIEW]), frame(&[TILE])]));
        assert!(!runs(TILE, &[frame(&[VIEW, TILE])]));
        assert!(!runs(TILE, &[]));
    }

    #[test]
    fn a_process_of_the_view_alone_may_end() {
        assert!(only_of(ORIGIN, &[frame(&[VIEW, TILE])]));
        assert!(only_of(
            ORIGIN,
            &[frame(&[VIEW, TILE]), frame(&[VIEW, TILE])]
        ));
        assert!(only_of(ORIGIN, &[frame(&[ORIGIN, TILE])]));
    }

    #[test]
    fn a_process_that_hosts_a_page_of_berth_never_ends() {
        assert!(!only_of(ORIGIN, &[frame(&[TILE])]));
        assert!(!only_of(ORIGIN, &[frame(&[VIEW, TILE]), frame(&[TILE])]));
        assert!(!only_of(ORIGIN, &[frame(&["about:blank"])]));
    }

    #[test]
    fn a_process_is_a_tile_s_only_while_it_runs_its_view() {
        const OTHER: &str = "http://tauri.localhost/index.html?view=widget&id=4";
        let nested = frame(&["about:srcdoc", VIEW, TILE]);
        assert!(some_in(TILE, &[frame(&[VIEW, OTHER]), nested]));
        assert!(!some_in(TILE, &[frame(&[VIEW, OTHER])]));
        assert!(!some_in(TILE, &[]));
    }

    #[test]
    fn a_preview_two_pages_deep_is_the_settings_page_s() {
        const SETTINGS: &str = "http://tauri.localhost/index.html?view=settings";
        const HOST: &str = "http://tauri.localhost/index.html?view=preview-host";
        let preview = frame(&[VIEW, HOST, SETTINGS]);
        assert!(only_of(ORIGIN, std::slice::from_ref(&preview)));
        assert!(some_in(SETTINGS, &[preview]));
        assert!(!only_of(ORIGIN, &[frame(&[HOST, SETTINGS])]));
    }

    #[test]
    fn a_process_without_a_frame_is_left_alone() {
        assert!(!only_of(ORIGIN, &[]));
        assert!(!only_of(ORIGIN, &[frame(&[])]));
    }

    #[test]
    fn a_frame_opened_by_the_view_does_not_spare_it() {
        let nested = frame(&["about:srcdoc", "about:blank", VIEW, TILE]);
        assert!(only_of(ORIGIN, &[frame(&[VIEW, TILE]), nested]));
    }

    #[test]
    fn another_address_is_not_the_widget_s() {
        for other in [
            "http://berth-widget.demo2-widget.localhost/",
            "http://berth-widget.demo-widget.localhost.example.com/",
            "http://berth-widget.demo-widget.localhost:8080/",
            "http://berth-widget.demo-widget.localhost@example.com/",
            "",
        ] {
            assert!(!only_of(ORIGIN, &[frame(&[other, TILE])]), "{other}");
        }
    }

    #[test]
    fn a_process_that_took_over_an_id_is_not_the_one_listed() {
        const VIEW2: &str = "msedgewebview2.exe";
        let path = r"C:\Program Files (x86)\Microsoft\EdgeWebView\MSEdgeWebView2.exe";
        assert!(is_the_one_listed(VIEW2, path, 99, 100));
        assert!(!is_the_one_listed(VIEW2, path, 100, 100));
        assert!(!is_the_one_listed(VIEW2, path, 101, 100));
        for other in [
            r"C:\Windows\notepad.exe",
            r"C:\msedgewebview2.exe\notepad.exe",
            r"C:\not-msedgewebview2.exe",
            "",
        ] {
            assert!(!is_the_one_listed(VIEW2, other, 99, 100), "{other}");
        }
    }
}
