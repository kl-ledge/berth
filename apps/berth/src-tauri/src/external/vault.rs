//! The keys and accounts of the widgets, each under `Berth/widget/<id>/<setting>` in Windows'
//! Credential Manager and nowhere else. An account's name is the credential's user name, so
//! that it is on no disk either.
//!
//! What it knows without asking Windows again is only what is there, and the accounts' names.
//! Whether a widget may keep something is asked under the lock that erasing takes: once a
//! widget lost its agreement and was erased, nothing late is written.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::external::secret::{Secret, Secrets, SignedIn};
use berth_core::layout::WidgetKind;

/// Where secrets are kept: Windows, or a test's own.
pub trait Store {
    /// The user name and the secret under `target`.
    fn read(&self, target: &str) -> io::Result<Option<(String, String)>>;
    /// Keeps `secret` under `target`, in place of the former.
    fn write(&self, target: &str, user: &str, secret: &str) -> io::Result<()>;
    /// Deletes what is under `target`, if anything.
    fn delete(&self, target: &str) -> io::Result<()>;
    /// The targets that start with `prefix`.
    fn targets(&self, prefix: &str) -> io::Result<Vec<String>>;
}

/// What is there for one widget: the user names, empty for a key, by setting.
type Names = BTreeMap<String, String>;

/// See the module.
pub struct Vault<S> {
    store: S,
    /// Held for the whole of a change in the store.
    names: Mutex<BTreeMap<WidgetKind, Names>>,
    /// The sign-ins under way, one for a widget at most, and the last number given. Never held
    /// while the store works: the main thread gives them up.
    signing: Mutex<(u64, BTreeMap<WidgetKind, u64>)>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What every target of `kind` starts with. The end keeps `jeu-2` out of `jeu`.
fn prefix(kind: &WidgetKind) -> String {
    format!("Berth/widget/{}/", kind.as_str())
}

fn target(kind: &WidgetKind, setting: &str) -> String {
    prefix(kind) + setting
}

impl<S: Store> Vault<S> {
    /// Nothing known yet of what `store` holds.
    pub fn new(store: S) -> Self {
        Self {
            store,
            names: Mutex::default(),
            signing: Mutex::default(),
        }
    }

    /// Looks for what is there for the `settings` of `kind`. What cannot be read is taken for
    /// absent.
    pub fn load(&self, kind: &WidgetKind, settings: &BTreeSet<String>) {
        let mut names = locked(&self.names);
        let found = settings.iter().filter_map(|setting| {
            let (user, _) = self.store.read(&target(kind, setting)).ok()??;
            Some((setting.clone(), user))
        });
        let found = found.collect();
        names.insert(kind.clone(), found);
    }

    /// Gives `tell` the settings of `kind` that have something, before anything else changes.
    pub fn tell_filled<T>(&self, kind: &WidgetKind, tell: impl FnOnce(BTreeSet<String>) -> T) -> T {
        let names = locked(&self.names);
        let known = names.get(kind).into_iter().flat_map(Names::keys);
        tell(known.cloned().collect())
    }

    /// The names of the accounts of `kind` signed in to. A key has none.
    pub fn accounts(&self, kind: &WidgetKind) -> Names {
        let mut names = locked(&self.names).get(kind).cloned().unwrap_or_default();
        names.retain(|_, name| !name.is_empty());
        names
    }

    /// The secrets of `kind` for `settings`, to give to its program.
    pub fn secrets(&self, kind: &WidgetKind, settings: &BTreeSet<String>) -> Secrets {
        let _names = locked(&self.names);
        let read = settings.iter().filter_map(|setting| {
            let (_, secret) = self.store.read(&target(kind, setting)).ok()??;
            Some((setting.clone(), Secret::new(secret).ok()?))
        });
        read.collect()
    }

    /// Keeps a key, if the widget is `allowed`; returns whether it was.
    ///
    /// # Errors
    /// When Windows refuses.
    pub fn set(
        &self,
        kind: &WidgetKind,
        setting: &str,
        secret: &Secret,
        allowed: impl FnOnce() -> bool,
    ) -> io::Result<bool> {
        let mut names = locked(&self.names);
        if !allowed() {
            return Ok(false);
        }
        self.write(&mut names, kind, setting, "", secret)?;
        Ok(true)
    }

    fn write(
        &self,
        names: &mut BTreeMap<WidgetKind, Names>,
        kind: &WidgetKind,
        setting: &str,
        user: &str,
        secret: &Secret,
    ) -> io::Result<()> {
        self.store
            .write(&target(kind, setting), user, secret.expose())?;
        let known = names.entry(kind.clone()).or_default();
        known.insert(setting.to_owned(), user.to_owned());
        Ok(())
    }

    /// Deletes a key, or an account's secret.
    ///
    /// # Errors
    /// When Windows refuses: it is still there.
    pub fn remove(&self, kind: &WidgetKind, setting: &str) -> io::Result<()> {
        let mut names = locked(&self.names);
        self.delete(&mut names, kind, setting)
    }

    fn delete(
        &self,
        names: &mut BTreeMap<WidgetKind, Names>,
        kind: &WidgetKind,
        setting: &str,
    ) -> io::Result<()> {
        self.store.delete(&target(kind, setting))?;
        if let Some(known) = names.get_mut(kind) {
            known.remove(setting);
        }
        Ok(())
    }

    /// Begins a sign-in; `None` while another one of the widget waits.
    pub fn begin(&self, kind: &WidgetKind) -> Option<u64> {
        let mut signing = locked(&self.signing);
        let (last, waiting) = &mut *signing;
        if waiting.contains_key(kind) {
            return None;
        }
        *last += 1;
        waiting.insert(kind.clone(), *last);
        Some(*last)
    }

    /// Ends the sign-in `one`; returns whether it was still wanted.
    pub fn end(&self, kind: &WidgetKind, one: u64) -> bool {
        let waiting = &mut locked(&self.signing).1;
        let wanted = waiting.get(kind) == Some(&one);
        if wanted {
            waiting.remove(kind);
        }
        wanted
    }

    /// Ends the sign-in of `kind`, whose answer will not be kept.
    pub fn give_up(&self, kind: &WidgetKind) {
        locked(&self.signing).1.remove(kind);
    }

    /// Keeps what the sign-in `one` gave, if nothing ended it and the widget is `allowed`;
    /// returns whether it was.
    ///
    /// # Errors
    /// When Windows refuses.
    pub fn keep(
        &self,
        kind: &WidgetKind,
        one: u64,
        setting: &str,
        signed: &SignedIn,
        allowed: impl FnOnce() -> bool,
    ) -> io::Result<bool> {
        let mut names = locked(&self.names);
        if !self.end(kind, one) || !allowed() {
            return Ok(false);
        }
        self.write(&mut names, kind, setting, &signed.label, &signed.secret)?;
        Ok(true)
    }

    /// Replaces the secret of an account with the program's, or signs out for `None`. Only
    /// while it is signed in: a late one would undo what the person did. Returns whether what
    /// the settings show changed.
    ///
    /// # Errors
    /// When Windows refuses.
    pub fn renew(
        &self,
        kind: &WidgetKind,
        setting: &str,
        secret: Option<&Secret>,
        allowed: impl FnOnce() -> bool,
    ) -> io::Result<bool> {
        let mut names = locked(&self.names);
        let user = names
            .get(kind)
            .and_then(|known| known.get(setting))
            .cloned();
        let Some(user) = user.filter(|_| allowed()) else {
            return Ok(false);
        };
        if let Some(secret) = secret {
            self.write(&mut names, kind, setting, &user, secret)?;
            return Ok(false);
        }
        self.delete(&mut names, kind, setting)?;
        Ok(true)
    }

    /// Deletes all there is for `kind`, whatever its `widget.json` says, and ends its sign-in.
    ///
    /// # Errors
    /// The first refusal of Windows; the rest is deleted all the same.
    pub fn erase(&self, kind: &WidgetKind) -> io::Result<()> {
        let mut names = locked(&self.names);
        self.give_up(kind);
        let mut result = Ok(());
        let mut kept = BTreeSet::new();
        let start = prefix(kind);
        for target in self.store.targets(&start)? {
            if let Err(e) = self.store.delete(&target) {
                kept.extend(target.get(start.len()..).map(str::to_lowercase));
                result = result.and(Err(e));
            }
        }
        if let Some(known) = names.get_mut(kind) {
            known.retain(|setting, _| kept.contains(&setting.to_lowercase()));
        }
        result
    }
}

#[cfg(test)]
mod tests;
