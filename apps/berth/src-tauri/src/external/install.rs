//! Installs and removes external widgets, as the person asks in the settings.
//!
//! An archive chosen is unpacked at once beside the widgets, where it waits under a token,
//! used once, for the person's answer. Everything here blocks on the disk, [`pick`] on the
//! person too: never call it on the main thread.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};

use berth_core::external::installable;
use berth_core::layout::WidgetKind;
use berth_shell::{Launch, WindowHandle};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::archive::{self, Refused};
use super::folders::{self, Problem};
use super::program;
use super::scan;
use super::secrets;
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
        /// The widget it installs.
        id: WidgetKind,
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
    /// Its name as the settings list it, which may differ from the new one's; its folder's
    /// when its manifest is in error.
    pub name: String,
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
    let Some(_one) = only_one(&PICKING) else {
        return Ok(Picked::Cancelled);
    };
    let chosen = berth_shell::pick_file(owner, "Installer un widget", "Widget (*.zip)", "*.zip");
    let Some(path) = chosen.map_err(|e| {
        told(
            "file dialog",
            &e,
            "La fenêtre de choix du fichier n’a pas pu s’ouvrir.",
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
        Some(match &found.manifest {
            Ok(m) => Replaced {
                name: m.name.clone(),
                version: m.version.clone(),
            },
            Err(_) => Replaced {
                name: found.folder.clone(),
                version: None,
            },
        })
    })
}

/// `lock`, unless it is held. A thread that panicked with it no longer holds it.
fn only_one(lock: &Mutex<()>) -> Option<MutexGuard<'_, ()>> {
    match lock.try_lock() {
        Ok(one) => Some(one),
        Err(TryLockError::Poisoned(one)) => Some(one.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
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
        id: manifest.id.clone(),
        folder,
        replaces: replaces.is_some(),
    });
    Ok(Picked::Ready {
        token,
        id: manifest.id,
        name: manifest.name,
        version: manifest.version,
        replaces,
    })
}

/// Installs the archive that waits under `token`, in place of the widget it replaces, whose
/// settings, secrets and tiles stay. The person is asked again before its program runs.
///
/// # Errors
///
/// The French line shown; the widget did not change, and the archive has to be chosen again. The
/// person is asked about it again only if its former folder did not come back.
pub fn install(app: &AppHandle, token: &str) -> Result<(), String> {
    let one = take(token).ok_or("Ce fichier n’est plus disponible. Choisissez-le à nouveau.")?;
    // Until the new folder is there and was looked at.
    let Some(_held) = program::hold(app, &one.id) else {
        folders::delete_or_log(&one.folder);
        return Err(kept(one.id.as_str(), &Problem::Busy));
    };
    let swapped = {
        // No scan may see the widget missing between the two renames: a stuck view would lose
        // its frame before its process is ended.
        let _no_scan = LAST.lock().unwrap_or_else(PoisonError::into_inner);
        let root = berth_shell::widgets_dir();
        if !folders::agreement_stays(&root, &one.id) {
            // Before the new folder is there: it never has what another widget was allowed.
            forbid(app, std::slice::from_ref(&one.id));
        }
        let mut stood = None;
        let swapped = folders::install(&root, &one.id, &one.folder, one.replaces, || {
            let asked = app::change_on_disk(app, |core| core.ask_external_again(&one.id));
            let (was, saved) = match asked {
                Ok(was) => (was, Ok(())),
                Err((was, e)) => (was, Err(Problem::Unsaved(e.to_string()))),
            };
            stood = was;
            saved
        });
        if let Some(stood) = stood.filter(|_| swapped.is_err()) {
            let folder = scan::manifest_of(&root, &one.id);
            app::change(app, |core| {
                core.undo_asking(&one.id, &stood, folder.as_ref());
                true
            });
        }
        if swapped.is_ok() {
            // Once more: the person may have answered for the former folder meanwhile.
            app::change(app, |core| {
                core.ask_external_again(&one.id);
                true
            });
        }
        swapped
    };
    match swapped {
        Ok(old) => {
            rescan(app);
            for folder in &old {
                folders::delete_or_log(folder);
            }
            Ok(())
        }
        Err(e) => {
            folders::delete_or_log(&one.folder);
            Err(kept(one.id.as_str(), &e))
        }
    }
}

/// Withdraws the agreements given to `widgets`, if any, and deletes their secrets.
pub(super) fn forbid(app: &AppHandle, widgets: &[WidgetKind]) {
    for kind in widgets {
        secrets::erase(app, kind, || {
            // Logged there, and written again later.
            let _ = app::change_on_disk(app, |core| core.forbid_external(kind));
        });
    }
}

/// Drops the archive that waits under `token`: the person does not install it.
pub fn discard(token: &str) {
    drop_waiting(Some(token));
}

/// Removes the widget `id`: its folder, then its settings and its secrets. Its tiles stay.
///
/// # Errors
///
/// The French line shown. Nothing changed, unless it says that only its secrets are left.
pub fn uninstall(app: &AppHandle, id: &str) -> Result<(), String> {
    let kind = installable(id).ok_or_else(|| kept(id, &Problem::Unknown))?;
    let _held = program::hold(app, &kind).ok_or_else(|| kept(id, &Problem::Busy))?;
    let mut erased = true;
    folders::remove(
        &berth_shell::widgets_dir(),
        id,
        |kind| app.state::<Shared>().lock().installed(kind).is_some(),
        || rescan(app),
        |kind| {
            erased = secrets::erase(app, kind, || {
                app::change(app, |core| {
                    core.forget_external(kind);
                    true
                })
            });
            program::delete_kept(kind);
        },
    )
    .map_err(|problem| kept(id, &problem))?;
    if erased {
        Ok(())
    } else {
        Err(secrets_left())
    }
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

/// Shown when the widget is gone and its secrets are not.
fn secrets_left() -> String {
    let root = berth_shell::widget_secrets();
    let place = root.trim_end_matches('/');
    format!("Le widget est désinstallé, mais Windows n’a pas supprimé ses clés et ses comptes. Berth réessaiera à son prochain démarrage. Ils sont dans le Gestionnaire d’identification, sous « {place} ».")
}

const NO_FOLDER: &str = "Le dossier des widgets n’a pas pu être ouvert.";

/// Logs why the folder of widget `id` was left as it is, and returns the line shown.
fn kept(id: &str, problem: &Problem) -> String {
    let detail = problem.detail();
    // `Debug` escapes an id that is not one.
    log::line(&format!("external widgets: {id:?}: {problem} {detail}"));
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
        folders::delete_or_log(&one.folder);
    }
}

#[cfg(test)]
mod tests;
