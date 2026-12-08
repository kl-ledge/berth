//! Commands of the session menu: the Recycle Bin, lock, sleep, restart and shut down.
//!
//! The actions block (Windows' confirmations, Berth's own for restart and shut down), so
//! they run on a blocking task.

use berth_shell::SessionAction;
use serde::Deserialize;
use tauri::WebviewWindow;

use crate::log;

/// A session action as the view sends it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SessionCommand {
    /// Open the Recycle Bin.
    OpenRecycleBin,
    /// Empty the Recycle Bin, after Windows' confirmation.
    EmptyRecycleBin,
    /// Lock the session.
    Lock,
    /// Put the computer to sleep.
    Sleep,
    /// Restart, after a confirmation.
    Restart,
    /// Shut down, after a confirmation.
    ShutDown,
}

impl From<SessionCommand> for SessionAction {
    fn from(command: SessionCommand) -> SessionAction {
        match command {
            SessionCommand::OpenRecycleBin => SessionAction::OpenRecycleBin,
            SessionCommand::EmptyRecycleBin => SessionAction::EmptyRecycleBin,
            SessionCommand::Lock => SessionAction::Lock,
            SessionCommand::Sleep => SessionAction::Sleep,
            SessionCommand::Restart => SessionAction::Restart,
            SessionCommand::ShutDown => SessionAction::ShutDown,
        }
    }
}

/// Performs `action`, without waiting for it or its confirmation, which the calling
/// `window` owns so that it opens in front.
#[tauri::command]
pub async fn session_action(window: WebviewWindow, action: SessionCommand) {
    let owner = crate::windows::native_handle(&window).ok();
    tauri::async_runtime::spawn_blocking(move || {
        berth_shell::run_session_action(action.into(), owner)
    });
}

/// Whether the Recycle Bin is empty; `true` when Windows cannot say.
#[tauri::command]
pub async fn recycle_bin_is_empty() -> bool {
    tauri::async_runtime::spawn_blocking(berth_shell::recycle_bin_is_empty)
        .await
        .unwrap_or_else(|e| {
            log::line(&format!("recycle bin: {e}"));
            true
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_commands_are_camel_case() {
        let parse = |s: &str| serde_json::from_str::<SessionCommand>(s).ok();
        assert_eq!(
            parse(r#""emptyRecycleBin""#),
            Some(SessionCommand::EmptyRecycleBin)
        );
        assert_eq!(parse(r#""shutDown""#), Some(SessionCommand::ShutDown));
        assert_eq!(parse(r#""shutdown""#), None);
        assert_eq!(
            SessionAction::from(SessionCommand::OpenRecycleBin),
            SessionAction::OpenRecycleBin
        );
    }
}
