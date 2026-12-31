//! Ends the process of an external widget's view that no longer answers.
//!
//! The tiles of one widget, its preview and its view of the bar share it, so they stop together. A failure is logged and changes
//! nothing: the tile shows its error card either way.

use std::time::Duration;

use berth_core::layout::{InstanceId, WidgetKind};
use berth_shell::Stopped;
use tauri::{AppHandle, Manager, WebviewWindow};
use tokio::sync::oneshot;

use super::{bar_host, serve};
use crate::app::Shared;
use crate::log;

/// Longest wait for the process to be gone. The tile shows the widget again only after it.
const DEADLINE: Duration = Duration::from_secs(5);

/// Ends the process that runs the view of tile `id`, shown by `window`, and waits until it is
/// gone. The view's frame must still be in its page.
pub async fn stop(app: &AppHandle, window: &WebviewWindow, id: InstanceId) {
    if let Some(kind) = kind_of(app, id) {
        stop_kind(window, &kind, &format!("tile {}", id.0)).await;
    }
}

/// Ends the process that runs the view of widget `kind` in the page of `window`, and waits
/// until it is gone. The view's frame must still be there; `place` names it in the log.
pub async fn stop_kind(window: &WebviewWindow, kind: &str, place: &str) {
    let app = window.app_handle();
    let known = WidgetKind::parse(kind);
    // Asked first: one that waits for its window, or that comes meanwhile, has its own process.
    let bars = known.and_then(|kind| Some((bar_host::running(app, &kind)?, kind)));
    let ended = ended(window, serve::origin(kind)).await;
    if let Some((view, kind)) = bars.filter(|_| took_the_bars(&ended)) {
        bar_host::stopped(app, &kind, view);
    }
    let outcome = match ended {
        Ok(stopped) => describe(&stopped),
        Err(e) => format!("process not ended: {e}"),
    };
    log::line(&format!(
        "external widgets: {kind} is stuck in {place}, {outcome}"
    ));
}

/// Whether the view of the bar is to be taken for ended: the tiles, the preview and the bar
/// share a process, and nobody else would tell its page.
fn took_the_bars(ended: &Result<Stopped, String>) -> bool {
    ended.as_ref().is_ok_and(|stopped| stopped.gone > 0)
}

/// The widget shown by tile `id`.
pub fn kind_of(app: &AppHandle, id: InstanceId) -> Option<String> {
    let shared = app.state::<Shared>();
    let core = shared.lock();
    let tile = core.settings().instances.iter().find(|i| i.id == id)?;
    Some(tile.kind.as_str().to_owned())
}

/// `stopped` as a line of the log.
fn describe(stopped: &Stopped) -> String {
    let mut line = format!("{} process ended", stopped.gone);
    if stopped.spared > 0 {
        line += &format!(", {} spared (id reused)", stopped.spared);
    }
    for failure in &stopped.failures {
        line += &format!(", one not ended: {failure}");
    }
    line
}

/// Ends the processes that run views of `origin` and nothing else, one of them at least in the
/// page of `window`, and waits for the answer.
async fn ended(window: &WebviewWindow, origin: String) -> Result<Stopped, String> {
    let (done, answer) = oneshot::channel();
    window
        .with_webview(move |view| {
            let tell = move |ended: std::io::Result<Stopped>| {
                // The tile no longer waits.
                let _ = done.send(ended);
            };
            if let Err(e) = berth_shell::stop_frame_process(&view.controller(), &origin, tell) {
                log::line(&format!("external widgets: no list of processes: {e}"));
            }
        })
        .map_err(|e| e.to_string())?;
    match tokio::time::timeout(DEADLINE, answer).await {
        Ok(Ok(ended)) => ended.map_err(|e| e.to_string()),
        Ok(Err(_)) => Err("WebView2 gave no answer".into()),
        Err(_) => Err("WebView2 took too long".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_ended_for_a_tile_or_the_preview_is_ended_for_the_bar() {
        let ended = |gone| {
            Ok(Stopped {
                gone,
                ..Stopped::default()
            })
        };
        assert!(took_the_bars(&ended(1)));
        assert!(!took_the_bars(&ended(0)));
        assert!(!took_the_bars(&Err("refused".into())));
    }

    #[test]
    fn the_log_tells_what_was_ended_and_what_was_not() {
        let mut stopped = Stopped {
            gone: 1,
            ..Stopped::default()
        };
        assert_eq!(describe(&stopped), "1 process ended");
        stopped.spared = 1;
        stopped.failures.push(std::io::Error::other("refused"));
        assert_eq!(
            describe(&stopped),
            "1 process ended, 1 spared (id reused), one not ended: refused"
        );
    }
}
