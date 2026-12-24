//! Commands of the file manager: choosing it, showing the dock's Files slot, and the checks
//! the settings page makes on a program path.
//!
//! Those that read the disk or the registry run on a blocking task: a program path may be
//! on a network share that takes seconds to answer.

use std::path::Path;

use berth_core::core::Refusal;
use berth_core::files::FileManager;
use tauri::AppHandle;

use crate::app;
use crate::dock::running;
use crate::log;

/// Chooses the file manager of the Files slot and of "show in folder"; the slot's icon is
/// read again for the new program.
///
/// # Errors
///
/// [`Refusal::EmptyProgram`] when the program path is empty once cleaned.
#[tauri::command]
pub async fn set_file_manager(app: AppHandle, manager: FileManager) -> Result<(), Refusal> {
    app::intent(&app, |core| core.set_file_manager(manager))?;
    running::refresh_pinned(&app);
    Ok(())
}

/// Shows (`on`) or hides the Files slot in the dock.
#[tauri::command]
pub async fn set_files_in_dock(app: AppHandle, on: bool) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_files_in_dock(on);
        Ok(())
    })?;
    running::refresh_pinned(&app);
    Ok(())
}

/// Whether `path`, with the spaces and quotes around it dropped, is an existing file.
#[tauri::command]
pub async fn file_program_exists(path: String) -> bool {
    tauri::async_runtime::spawn_blocking(move || program_exists(&path))
        .await
        .unwrap_or_else(|e| {
            log::line(&format!("file program: {e}"));
            false
        })
}

/// Total Commander's executable when it is installed.
#[tauri::command]
pub async fn detect_total_commander() -> Option<String> {
    tauri::async_runtime::spawn_blocking(berth_shell::total_commander_exe)
        .await
        .unwrap_or_else(|e| {
            log::line(&format!("total commander: {e}"));
            None
        })
}

/// Hold's executable when it is installed.
#[tauri::command]
pub async fn detect_hold() -> Option<String> {
    tauri::async_runtime::spawn_blocking(berth_shell::hold_exe)
        .await
        .unwrap_or_else(|e| {
            log::line(&format!("hold: {e}"));
            None
        })
}

/// Whether `path`, cleaned as the core stores a program path, names a file.
fn program_exists(path: &str) -> bool {
    Path::new(path.trim().trim_matches('"').trim()).is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quoted_program_path_is_found() {
        let exe = std::env::current_exe().expect("the test executable");
        let quoted = format!(" \"{}\" ", exe.display());
        assert!(program_exists(&quoted));
    }

    #[test]
    fn a_folder_is_not_a_program() {
        let dir = std::env::temp_dir();
        assert!(!program_exists(&dir.display().to_string()));
    }
}
