//! Ties the [`vault`](super::vault) to Windows, to the snapshot and to the programs: what the
//! settings window asks, and what an agreement withdrawn or a widget removed takes away.
//!
//! Everything here waits for Windows: never call it on the main thread, nor with the core
//! lock held.

use std::collections::BTreeSet;
use std::io;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;

use berth_core::core::Found;
use berth_core::external::live::Names;
use berth_core::external::secret::{Secret, SignedIn, Typed};
use berth_core::external::{AccountField, SettingKind};
use berth_core::layout::WidgetKind;
use berth_shell::credentials;
use tauri::{AppHandle, Manager};

use super::program::{self, Programs, Renewed};
use super::vault::{refusal, Store, Told};
use crate::app::{publish_snapshot_later, Shared};

/// Shown when the widget changed, or lost its agreement, while its page was open.
const CHANGED: &str = "Ce widget a changé. Rouvrez sa page et réessayez.";

/// Between a change and its first check, then between two checks.
const CHECK: Duration = Duration::from_secs(2);

/// Windows' Credential Manager. Each change it takes is told, for [`check`].
pub struct Windows(pub Sender<()>);

/// Checks the changes that are told, on a thread of its own, for as long as Berth runs. Asks
/// Windows nothing when there was none.
pub(super) fn check(app: &AppHandle, changed: Receiver<()>) {
    let app = app.clone();
    thread::spawn(move || {
        while changed.recv().is_ok() {
            loop {
                thread::sleep(CHECK);
                // Those told meanwhile are checked with the others.
                changed.try_iter().for_each(drop);
                let checked = app.state::<Programs>().vault.check();
                if checked.again + checked.lost > 0 {
                    crate::log::line(&format!(
                        "external widgets: credentials: Windows lost changes: {} made again, {} given up",
                        checked.again, checked.lost
                    ));
                }
                checked
                    .changed
                    .iter()
                    .for_each(|kind| self::changed(&app, kind));
                if !checked.more {
                    break;
                }
            }
        }
    });
}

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
        credentials::delete_now(target)
    }

    fn targets(&self, prefix: &str) -> io::Result<Vec<String>> {
        credentials::targets(prefix)
    }

    fn changed(&self) {
        // The thread that checks lives as long as Berth.
        let _ = self.0.send(());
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
    refusal(e).into()
}

/// Finds what is there for each widget just `found` in the folders, even for one that declares
/// no secret any more or is in error. Before the core knows
/// these: no program starts before its accounts are known.
pub(super) fn load(app: &AppHandle, found: &[Found]) {
    let mut kinds = Vec::new();
    for one in found {
        let names = one.manifest.as_ref().map(Names::of).unwrap_or_default();
        if let Some(kind) = WidgetKind::parse(&one.folder) {
            let loaded = app.state::<Programs>().vault.load(&kind, &names.secrets);
            if let Err(e) = loaded {
                refused(&kind, &e);
            }
            kinds.push(kind);
        }
    }
    kinds.iter().for_each(|kind| publish(app, kind));
}

/// The secrets to give to the program of `kind`; `None` when Windows refuses.
pub(super) fn told(
    app: &AppHandle,
    kind: &WidgetKind,
    settings: &BTreeSet<String>,
) -> Option<Told> {
    let told = app.state::<Programs>().vault.secrets(kind, settings);
    told.inspect_err(|e| drop(refused(kind, e))).ok()
}

/// Tries again to delete what Windows refused to delete in a former run. Nothing else: the
/// settings may be new or put back, where an agreement that is not there says nothing.
pub(super) fn sweep(app: &AppHandle) {
    let agreed = |kind: &WidgetKind| app.state::<Shared>().lock().has_agreement(kind);
    let swept = app.state::<Programs>().vault.sweep(agreed);
    for (kind, erased) in swept {
        if let Err(e) = erased {
            refused(&kind, &e);
        }
        publish(app, &kind);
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

/// After a secret changed: the snapshot, the open page and the program hear it.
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
    let one = programs.vault.begin(&kind, &setting);
    let one = one.ok_or("Une connexion est déjà en cours.")?;
    // Looked at after it began: closing the page from now on ends it.
    let answer = if programs.page().as_ref() == Some(&kind) {
        let answer = programs.sign_in(kind.clone(), setting.clone(), one, typed);
        answer.await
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
        let programs = app.state::<Programs>();
        let kept = programs.vault.keep(&kind, one, &setting, &signed, still);
        if !matches!(kept, Ok(true)) {
            // It believes it has the new account: told again, it goes on with the former.
            programs.secrets_changed(kind.clone());
        }
        if !kept.map_err(|e| refused(&kind, &e))? {
            return Err(CHANGED.into());
        }
        changed(&app, &kind);
        Ok(())
    })
    .await
}

/// Keeps the secret that the program of `kind` gives for an account, or signs out for `None`;
/// gives it back when Windows refuses. The agreement is enough: the program may be ended
/// because its folder changed.
pub(super) fn renew(app: &AppHandle, kind: &WidgetKind, one: Renewed) -> Option<Renewed> {
    let vault = &app.state::<Programs>().vault;
    let agreed = || app.state::<Shared>().lock().has_agreement(kind);
    match vault.renew(kind, &one.setting, one.number, one.secret.as_ref(), agreed) {
        Ok(changed) => {
            if changed {
                publish(app, kind);
                program::show_accounts(app, kind);
            }
            None
        }
        Err(e) => {
            refused(kind, &e);
            Some(one)
        }
    }
}

/// Has `allow` give `kind` its agreement, once nothing that another widget left under its name
/// is there. `None` when Windows refuses to delete it; nothing is allowed.
pub fn admit<T>(app: &AppHandle, kind: &WidgetKind, allow: impl FnOnce() -> T) -> Option<T> {
    let agreed = || app.state::<Shared>().lock().has_agreement(kind);
    let admitted = app.state::<Programs>().vault.admit(kind, agreed, allow);
    admitted.inspect_err(|e| drop(refused(kind, e))).ok()
}

/// Has `withdraw` take away the agreement of `kind`, then deletes all that is kept for it:
/// nothing late is written. Returns whether Windows accepted.
pub fn erase(app: &AppHandle, kind: &WidgetKind, withdraw: impl FnOnce()) -> bool {
    let erased = app.state::<Programs>().vault.erase(kind, withdraw);
    if let Err(e) = &erased {
        refused(kind, e);
    }
    publish(app, kind);
    program::show_accounts(app, kind);
    erased.is_ok()
}
