//! Which renderer processes hold nothing but one widget's view, and may be ended.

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

/// Whether the address `source` is at `origin` (scheme and host, without a final slash).
fn is_at(origin: &str, source: &str) -> bool {
    source
        .strip_prefix(origin)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: &str = "http://berth-widget.demo-widget.localhost";
    const VIEW: &str = "http://berth-widget.demo-widget.localhost/__berth/frame.html";
    const TILE: &str = "http://tauri.localhost/index.html?view=widget&id=3";

    fn frame(sources: &[&str]) -> Vec<String> {
        sources.iter().map(|&source| source.to_owned()).collect()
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
            "http://berth-widget.demo2-widget.localhost/__berth/frame.html",
            "http://berth-widget.demo-widget.localhost.example.com/",
            "http://berth-widget.demo-widget.localhost:8080/",
            "http://berth-widget.demo-widget.localhost@example.com/",
            "",
        ] {
            assert!(!only_of(ORIGIN, &[frame(&[other, TILE])]), "{other}");
        }
    }
}
