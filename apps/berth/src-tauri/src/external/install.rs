//! Installs and removes external widgets, as the person asks in the settings.
//!
//! An archive chosen is unpacked at once beside the widgets, where it waits under a token,
//! used once, for the person's answer. Everything here blocks on the disk, [`pick`] on the
//! person too: never call it on the main thread.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::external::is_plain_name;
use berth_core::layout::WidgetKind;
use berth_shell::{Launch, WindowHandle};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::archive::{self, Refused};
use super::folders::{self, Problem};
use super::{rescan, LAST};
use crate::app::{self, Shared};
use crate::log;

/// What choosing an archive gave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Picked {
    /// The person closed the dialog, or one is already open.
    Cancelled,
    /// The file is not a widget that Berth can install.
    Invalid {
        /// The file's name.
        file: String,
        /// The French line saying why.
        reason: String,
    },
    /// A widget waits to be installed.
    Ready {
        /// What [`install`] and [`discard`] ask for.
        token: String,
        /// The widget's name.
        name: String,
        /// Its version label, if it has one.
        version: Option<String>,
        /// The widget it would replace, if it is already there.
        replaces: Option<Replaced>,
    },
}

/// The widget in the folder that an archive would replace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Replaced {
    /// Its version label; `None` when it has none or its manifest is in error.
    pub version: Option<String>,
}

/// An archive unpacked, not installed yet.
struct Waiting {
    token: String,
    id: WidgetKind,
    folder: PathBuf,
    /// Whether the person is told that a widget is replaced.
    replaces: bool,
}

/// The one archive that waits: choosing another drops it.
static WAITING: Mutex<Option<Waiting>> = Mutex::new(None);

/// Held while the person chooses a file, so that there is one dialog at most.
static PICKING: Mutex<()> = Mutex::new(());

/// Whether what an earlier run left has been looked at: an archive unpacked before that, on a
/// slow disk, would be taken for a leftover.
static ALLOWED: AtomicBool = AtomicBool::new(false);

/// Lets archives be chosen, once the leftovers of an earlier run are listed.
pub(super) fn allow() {
    ALLOWED.store(true, Ordering::Release);
}

fn waiting() -> MutexGuard<'static, Option<Waiting>> {
    WAITING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Has the person choose a `.zip` in Windows' dialog, which belongs to `owner`, and unpacks
/// it to wait for [`install`].
///
/// # Errors
///
/// The French line shown when the dialog or the disk fails.
pub fn pick(app: &AppHandle, owner: WindowHandle) -> Result<Picked, String> {
    if !ALLOWED.load(Ordering::Acquire) {
        return Err("Berth lit encore vos widgets. Réessayez dans un instant.".into());
    }
    let Ok(_one) = PICKING.try_lock() else {
        return Ok(Picked::Cancelled);
    };
    let chosen = berth_shell::pick_file(owner, "Installer un widget", "Widget (*.zip)", "*.zip");
    let Some(path) = chosen.map_err(|e| {
        told(
            "file dialog",
            &e,
            "La fenêtre de choix du fichier n'a pas pu s'ouvrir.",
        )
    })?
    else {
        return Ok(Picked::Cancelled);
    };
    drop_waiting(None);
    let root = berth_shell::widgets_dir();
    fs::create_dir_all(&root).map_err(|e| told("widgets folder", &e, NO_FOLDER))?;
    stage(&root, &path, |id| {
        let shared = app.state::<Shared>();
        let core = shared.lock();
        let found = core.installed(id)?;
        let version = found.manifest.as_ref().ok().and_then(|m| m.version.clone());
        Some(Replaced { version })
    })
}

/// Unpacks `path` under `root` and has it wait; `installed` tells the widget it would replace.
fn stage(
    root: &Path,
    path: &Path,
    installed: impl FnOnce(&WidgetKind) -> Option<Replaced>,
) -> Result<Picked, String> {
    let file = path.file_name().unwrap_or_default();
    let file = file.to_string_lossy().into_owned();
    let token = folders::new_token();
    let folder = folders::staging(root, &token);
    let manifest = match archive::unpack(path, &folder) {
        Ok(manifest) => manifest,
        Err(refused) => {
            let reason = refused.line(&file);
            log::line(&format!("external widgets: {reason} {}", refused.detail()));
            return match refused {
                Refused::Disk(_) => Err(reason),
                _ => Ok(Picked::Invalid { file, reason }),
            };
        }
    };
    let replaces = installed(&manifest.id);
    *waiting() = Some(Waiting {
        token: token.clone(),
        id: manifest.id,
        folder,
        replaces: replaces.is_some(),
    });
    Ok(Picked::Ready {
        token,
        name: manifest.name,
        version: manifest.version,
        replaces,
    })
}

/// Installs the archive that waits under `token`, in place of the widget it replaces, whose
/// settings and tiles stay.
///
/// # Errors
///
/// The French line shown; nothing changed, and the archive has to be chosen again.
pub fn install(app: &AppHandle, token: &str) -> Result<(), String> {
    let one = take(token).ok_or("Ce fichier n'attend plus. Choisissez-le à nouveau.")?;
    let swapped = {
        // No scan may see the widget missing between the two renames: a stuck view would lose
        // its frame before its process is ended.
        let _no_scan = LAST.lock().unwrap_or_else(PoisonError::into_inner);
        let root = berth_shell::widgets_dir();
        folders::install(&root, &one.id, &one.folder, one.replaces)
    };
    match swapped {
        Ok(previous) => {
            rescan(app);
            previous.iter().for_each(|folder| delete(folder));
            Ok(())
        }
        Err(e) => {
            delete(&one.folder);
            Err(kept(&one.id, &e))
        }
    }
}

/// Drops the archive that waits under `token`: the person does not install it.
pub fn discard(token: &str) {
    drop_waiting(Some(token));
}

/// Removes the widget `id`: its folder, then its settings. Its tiles stay.
///
/// # Errors
///
/// The French line shown; nothing changed.
pub fn uninstall(app: &AppHandle, id: &str) -> Result<(), String> {
    let known = WidgetKind::parse(id)
        .filter(|kind| is_plain_name(kind.as_str()))
        .filter(|kind| app.state::<Shared>().lock().installed(kind).is_some())
        .ok_or("Ce widget n'est plus installé.")?;
    let removed = folders::uninstall(&berth_shell::widgets_dir(), &known)
        .map_err(|problem| kept(&known, &problem))?;
    rescan(app);
    removed.iter().for_each(|folder| delete(folder));
    app::change(app, |core| {
        core.forget_external(&known);
        true
    });
    Ok(())
}

/// Opens the widgets folder in Windows' file explorer, making it if there is none yet.
///
/// # Errors
///
/// The French line shown.
pub fn open_folder() -> Result<(), String> {
    let root = berth_shell::widgets_dir();
    fs::create_dir_all(&root)
        .and_then(|()| berth_shell::launch(&Launch::File(root.display().to_string())))
        .map_err(|e| told("widgets folder", &e, NO_FOLDER))
}

const NO_FOLDER: &str = "Le dossier des widgets n'a pas pu être ouvert.";

/// Logs why the folder of widget `id` was left as it is, and returns the line shown.
fn kept(id: &WidgetKind, problem: &Problem) -> String {
    let detail = problem.detail();
    log::line(&format!(
        "external widgets: {}: {problem} {detail}",
        id.as_str()
    ));
    problem.to_string()
}

/// Logs `e`, which happened to `what`, and returns the `line` shown.
fn told(what: &str, e: &dyn std::fmt::Debug, line: &str) -> String {
    log::line(&format!("external widgets: {what}: {e:?}"));
    line.to_owned()
}

/// The archive that waits, if it is under `token`; it no longer waits.
fn take(token: &str) -> Option<Waiting> {
    waiting().take_if(|one| one.token == token)
}

/// Deletes the archive that waits, or only the one under `token`.
fn drop_waiting(token: Option<&str>) {
    let dropped = waiting().take_if(|one| token.is_none_or(|token| one.token == token));
    if let Some(one) = dropped {
        delete(&one.folder);
    }
}

/// Deletes a folder that no longer has a widget's name. What stays is ignored by the scan and
/// deleted at the next start.
pub(super) fn delete(folder: &Path) {
    if let Err(e) = folders::delete(folder) {
        log::line(&format!("external widgets: {}: {e}", folder.display()));
    }
}

#[cfg(test)]
mod tests;
