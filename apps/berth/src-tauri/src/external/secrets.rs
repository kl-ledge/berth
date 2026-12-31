//! Ties the [`vault`](super::vault) to Windows, to the snapshot and to the programs: what the
//! settings window asks, and what an agreement withdrawn or a widget removed takes away.
//!
//! Everything here waits for Windows: never call it on the main thread, nor with the core
//! lock held.

use std::io;

use berth_core::external::secret::{Secret, SignedIn, Typed};
use berth_core::external::{AccountField, SettingKind};
use berth_core::layout::WidgetKind;
use berth_shell::credentials;
use tauri::{AppHandle, Manager};

use super::program::{self, Programs};
use super::vault::Store;
use crate::app::{publish_snapshot_later, Shared};

/// Shown when Windows refuses to keep or to delete something.
const REFUSED: &str = "Windows n’a pas accepté cette modification. Réessayez.";

/// Shown when the widget changed, or lost its agreement, while its page was open.
const CHANGED: &str = "Ce widget a changé. Rouvrez sa page et réessayez.";

/// Windows' Credential Manager.
pub struct Windows;

impl Store for Windows {
    fn read(&self, target: &str) -> io::Result<Option<(String, String)>> {
        let Some(user) = credentials::read_user(target)? else {
            return Ok(None);
        };
        Ok(credentials::read(target)?.map(|secret| (user, secret)))
    }

    fn write(&self, target: &str, user: &str, secret: &str) -> io::Result<()> {
        credentials::write_as(target, user, secret)
    }

    fn delete(&self, target: &str) -> io::Result<()> {
        credentials::delete(target)
    }

    fn targets(&self, prefix: &str) -> io::Result<Vec<String>> {
        credentials::targets(prefix)
    }
}

fn is_allowed(app: &AppHandle, kind: &WidgetKind) -> bool {
    app.state::<Shared>().lock().is_allowed(kind)
}

/// The type of the setting `setting` of `kind`, as its folder is now.
fn declared(app: &AppHandle, kind: &WidgetKind, setting: &str) -> Option<SettingKind> {
    let shared = app.state::<Shared>();
    let core = shared.lock();
    let manifest = core.installed(kind)?.manifest.as_ref().ok()?;
    let spec = manifest.settings.iter().find(|spec| spec.id == setting)?;
    Some(spec.kind.clone())
}

/// What the account `setting` asks for; `None` when it is not an account.
fn account(app: &AppHandle, kind: &WidgetKind, setting: &str) -> Option<Vec<AccountField>> {
    match declared(app, kind, setting)? {
        SettingKind::Account { fields } => Some(fields),
        _ => None,
    }
}

/// Logs the refusal of Windows, without what it was about, and returns the line shown.
fn refused(kind: &WidgetKind, e: &io::Error) -> String {
    crate::log::line(&format!("external widgets: {kind:?}: credentials: {e}"));
    REFUSED.into()
}

/// Finds what is there for each widget that runs a program, after a look at the folders.
pub(super) fn load(app: &AppHandle) {
    let programs = app.state::<Shared>().lock().external_programs();
    for one in programs.iter().filter(|one| !one.names.secrets.is_empty()) {
        let vault = &app.state::<Programs>().vault;
        vault.load(&one.kind, &one.names.secrets);
        publish(app, &one.kind);
    }
}

/// Has the snapshot say what is there for `kind`.
pub(super) fn publish(app: &AppHandle, kind: &WidgetKind) {
    let programs = app.state::<Programs>();
    // Said in the order of the changes: the vault stays locked meanwhile.
    let changed = programs.vault.tell_filled(kind, |filled| {
        let shared = app.state::<Shared>();
        let mut core = shared.lock();
        core.set_external_filled(kind, filled)
    });
    if changed {
        publish_snapshot_later(app);
        program::look(app);
    }
}

/// After the person changed something: the snapshot, the open page and the program hear it.
fn changed(app: &AppHandle, kind: &WidgetKind) {
    publish(app, kind);
    program::show_accounts(app, kind);
    app.state::<Programs>().secrets_changed(kind.clone());
}

/// Keeps the key `text` that the person typed.
///
/// # Errors
///
/// The French line shown.
pub fn set(app: &AppHandle, kind: &WidgetKind, setting: &str, text: String) -> Result<(), String> {
    if !matches!(
        declared(app, kind, setting),
        Some(SettingKind::Secret { .. })
    ) {
        return Err(CHANGED.into());
    }
    let secret = Secret::new(text).map_err(|_| "Cette clé est vide ou trop longue.")?;
    let vault = &app.state::<Programs>().vault;
    let kept = vault.set(kind, setting, &secret, || is_allowed(app, kind));
    if !kept.map_err(|e| refused(kind, &e))? {
        return Err(CHANGED.into());
    }
    changed(app, kind);
    Ok(())
}

/// Deletes the key `setting`.
///
/// # Errors
///
/// The French line shown; the key is still there.
pub fn clear(app: &AppHandle, kind: &WidgetKind, setting: &str) -> Result<(), String> {
    let vault = &app.state::<Programs>().vault;
    let removed = vault.remove(kind, setting);
    removed.map_err(|e| refused(kind, &e))?;
    changed(app, kind);
    Ok(())
}

/// Signs out of the account `setting`, then tells the program.
///
/// # Errors
///
/// As [`clear`].
pub fn sign_out(app: &AppHandle, kind: &WidgetKind, setting: &str) -> Result<(), String> {
    clear(app, kind, setting)?;
    let programs = app.state::<Programs>();
    programs.sign_out(kind.clone(), setting.to_owned());
    Ok(())
}

/// Has the program sign in to the account `setting` with what the person typed, and keeps the
/// secret it answers, unless the page was closed or the widget changed meanwhile.
///
/// # Errors
///
/// The French line shown under the form.
pub async fn sign_in(
    app: AppHandle,
    kind: WidgetKind,
    setting: String,
    typed: Typed,
) -> Result<(), String> {
    let fields = account(&app, &kind, &setting).ok_or(CHANGED)?;
    if !typed.answers(&fields) {
        return Err("Remplissez tous les champs.".into());
    }
    let programs = app.state::<Programs>();
    let one = programs.vault.begin(&kind);
    let one = one.ok_or("Une connexion est déjà en cours.")?;
    // Looked at after it began: closing the page from now on ends it.
    let answer = if programs.page().as_ref() == Some(&kind) {
        programs.sign_in(kind.clone(), setting.clone(), typed).await
    } else {
        Err(CHANGED.into())
    };
    let signed = answer.and_then(|answer| SignedIn::read(&answer).map_err(str::to_owned));
    let signed = signed.inspect_err(|_| {
        programs.vault.end(&kind, one);
    })?;
    let app = app.clone();
    crate::commands::external::blocking(move || {
        // It may have asked for something else than what was there when it began.
        let still = || is_allowed(&app, &kind) && account(&app, &kind, &setting).is_some();
        let vault = &app.state::<Programs>().vault;
        let kept = vault.keep(&kind, one, &setting, &signed, still);
        if !kept.map_err(|e| refused(&kind, &e))? {
            return Err(CHANGED.into());
        }
        changed(&app, &kind);
        Ok(())
    })
    .await
}

/// Keeps the secret that the program of `kind` gives for the account `setting`, or signs out
/// for `None`.
pub(super) fn renew(app: &AppHandle, kind: &WidgetKind, setting: &str, secret: Option<&Secret>) {
    let vault = &app.state::<Programs>().vault;
    match vault.renew(kind, setting, secret, || is_allowed(app, kind)) {
        Ok(true) => {
            publish(app, kind);
            program::show_accounts(app, kind);
        }
        Ok(false) => {}
        Err(e) => {
            refused(kind, &e);
        }
    }
}

/// Deletes all that is kept for `kind`, which lost its agreement before: nothing late is
/// written. Returns whether Windows accepted.
pub fn erase(app: &AppHandle, kind: &WidgetKind) -> bool {
    let erased = app.state::<Programs>().vault.erase(kind);
    if let Err(e) = &erased {
        refused(kind, e);
    }
    publish(app, kind);
    program::show_accounts(app, kind);
    erased.is_ok()
}
