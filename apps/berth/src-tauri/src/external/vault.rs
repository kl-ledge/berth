//! The keys and accounts of the widgets, each under `Berth/widget/<id>/<setting>` in Windows'
//! Credential Manager and nowhere else (`Berth-dev/widget/…` for a debug build). An account's name is the credential's user name, so
//! that it is on no disk either.
//!
//! What it knows without asking Windows again is only what is there, and the accounts' names.
//! Whether a widget may keep something is asked under the lock that erasing takes: once a
//! widget lost its agreement and was erased, nothing late is written.
//!
//! Windows may still give the former secret just after it took a change, or lose the change
//! when another program writes at the same time. No change waits for that, since the programs'
//! thread makes some: what Windows took is remembered, is what counts, and is made again if
//! needed, until [`Vault::check`] found it there a few times.
//!
//! Each sign-in has a number. The program's later secrets for that account come with it, so
//! that one of a former sign-in never replaces, nor deletes, the secret of a newer one.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::external::secret::{Secret, Secrets, SignedIn};
use berth_core::layout::WidgetKind;

use super::left::Left;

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
    /// Told after each change it took: [`Vault::check`] is to be called a little later.
    fn changed(&self) {}
}

/// What was last written under a name, with its user name; `None` once deleted.
type Written = Option<(String, Secret)>;

/// How many checks in a row must find a change there, and how many may not in all.
const SEEN: u32 = 3;
const TRIES: u32 = 10;

/// A change that the store took and may still lose.
struct Change {
    kind: WidgetKind,
    target: String,
    written: Written,
    /// How many checks in a row found it there.
    seen: u32,
    /// How many did not.
    tries: u32,
}

impl Change {
    /// Whether it is what the store gives.
    fn is(&self, given: Option<&(String, String)>) -> bool {
        let written = self.written.as_ref().map(|(_, secret)| secret.expose());
        written == given.map(|(_, secret)| secret.as_str())
    }
}

/// The last changes.
#[derive(Default)]
struct Changes {
    /// By target in lower case.
    made: BTreeMap<String, Change>,
    /// The widgets erased by some of them, listed as left until those are checked.
    erased: BTreeSet<WidgetKind>,
}

/// What is there for one setting.
#[derive(Clone)]
struct Known {
    /// The account's name, empty for a key.
    user: String,
    /// The number of its sign-in; 0 for a key and for one of a former run.
    number: u64,
}

/// What is there for each widget, by setting.
type Names = BTreeMap<WidgetKind, BTreeMap<String, Known>>;

/// A sign-in under way.
struct Signing {
    number: u64,
    setting: String,
    /// What the program gave since it answered, before its answer was kept.
    newer: Option<Option<Secret>>,
}

/// What a program is told of its secrets.
#[derive(Default)]
pub struct Told {
    /// The secrets themselves.
    pub secrets: Secrets,
    /// The numbers of their sign-ins, which its later secrets come with.
    pub numbers: BTreeMap<String, u64>,
}

/// What [`Vault::check`] found.
#[derive(Default)]
pub struct Checked {
    /// How many changes were made again.
    pub again: usize,
    /// How many were given up: Windows never kept them.
    pub lost: usize,
    /// The widgets of those: what is known of them is what Windows has.
    pub changed: BTreeSet<WidgetKind>,
    /// Whether there is something to check later.
    pub more: bool,
}

/// The French line shown when Windows refuses to keep or to delete something.
pub fn refusal(e: &io::Error) -> &'static str {
    if e.kind() == io::ErrorKind::StorageFull {
        "Le coffre de Windows est plein. Supprimez des entrées dans le Gestionnaire d’identifiants, puis réessayez."
    } else {
        "Windows n’a pas accepté cette modification. Réessayez."
    }
}

/// See the module.
pub struct Vault<S> {
    store: S,
    /// What the name of all it keeps starts with.
    root: String,
    /// The widgets it refused to delete something of.
    left: Left,
    /// Held for the whole of a change in the store.
    names: Mutex<Names>,
    /// Only used with `names` held.
    changes: Mutex<Changes>,
    /// The sign-ins under way, one for a widget at most, and the last number given. Never held
    /// while the store works: the main thread gives them up.
    signing: Mutex<(u64, BTreeMap<WidgetKind, Signing>)>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether `target` starts with `start`, without case, as Windows compares them.
fn is_under(target: &str, start: &str) -> bool {
    let head = target.get(..start.len());
    head.is_some_and(|head| head.eq_ignore_ascii_case(start))
}

impl<S: Store> Vault<S> {
    /// Nothing known yet of what `store` holds under `root`; `left` is what a former run left.
    pub fn new(store: S, root: String, left: Left) -> Self {
        Self {
            store,
            root,
            left,
            names: Mutex::default(),
            changes: Mutex::default(),
            signing: Mutex::default(),
        }
    }

    /// What every target of `kind` starts with. The end keeps `jeu-2` out of `jeu`.
    fn prefix(&self, kind: &WidgetKind) -> String {
        format!("{}{}/", self.root, kind.as_str())
    }

    fn target(&self, kind: &WidgetKind, setting: &str) -> String {
        self.prefix(kind) + setting
    }

    /// The store took this change of `target`: it counts until the last check.
    fn took(&self, kind: &WidgetKind, target: &str, written: Written) {
        let change = Change {
            kind: kind.clone(),
            target: target.to_owned(),
            written,
            seen: 0,
            tries: 0,
        };
        let made = &mut locked(&self.changes).made;
        made.insert(target.to_lowercase(), change);
        self.store.changed();
    }

    /// Looks whether the store still has the last changes, and makes again those it lost. To be
    /// called a little after a change, and again as long as there is `more`. A later change of
    /// the same name took the place of the former: a key typed since is never deleted.
    pub fn check(&self) -> Checked {
        let mut names = locked(&self.names);
        let mut changes = locked(&self.changes);
        let Changes { made, erased } = &mut *changes;
        let mut checked = Checked::default();
        made.retain(|_, change| {
            match self.store.read(&change.target) {
                Ok(given) if change.is(given.as_ref()) => {
                    change.seen += 1;
                    return change.seen < SEEN;
                }
                Ok(_) if change.tries < TRIES => {
                    let again = match &change.written {
                        Some((user, secret)) => {
                            self.store.write(&change.target, user, secret.expose())
                        }
                        None => self.store.delete(&change.target),
                    };
                    checked.again += usize::from(again.is_ok());
                }
                _ => {}
            }
            change.seen = 0;
            change.tries += 1;
            if change.tries <= TRIES {
                return true;
            }
            checked.lost += 1;
            // Still listed as left: the next start tries again.
            erased.remove(&change.kind);
            self.know(&mut names, &change.kind, &change.target);
            checked.changed.insert(change.kind.clone());
            false
        });
        erased.retain(|kind| {
            let waits = made.values().any(|change| change.kind == *kind);
            if !waits {
                self.left.set(kind, false);
            }
            waits
        });
        checked.more = !made.is_empty();
        checked
    }

    /// Has `names` say what the store has under `target` of `kind`; as before when it refuses.
    fn know(&self, names: &mut Names, kind: &WidgetKind, target: &str) {
        let setting = target.get(self.prefix(kind).len()..);
        let (Some(setting), Ok(given)) = (setting, self.store.read(target)) else {
            return;
        };
        let known = names.entry(kind.clone()).or_default();
        let mut number = 0;
        known.retain(|one, known| {
            let other = !one.eq_ignore_ascii_case(setting);
            if !other {
                number = known.number;
            }
            other
        });
        if let Some((user, _)) = given {
            known.insert(setting.to_owned(), Known { user, number });
        }
    }

    /// The user name and the secret under `target`.
    fn read(&self, target: &str) -> io::Result<Option<(String, String)>> {
        if let Some(change) = locked(&self.changes).made.get(&target.to_lowercase()) {
            let written = change.written.as_ref();
            return Ok(written.map(|(user, secret)| (user.clone(), secret.expose().to_owned())));
        }
        self.store.read(target)
    }

    /// The targets that start with `start`.
    fn targets(&self, start: &str) -> io::Result<Vec<String>> {
        let mut targets = self.store.targets(start)?;
        // Checked again: other secrets of Berth's are beside these.
        targets.retain(|target| is_under(target, start));
        for change in locked(&self.changes).made.values() {
            let (target, written) = (&change.target, change.written.is_some());
            targets.retain(|one| written || !one.eq_ignore_ascii_case(target));
            let listed = targets.iter().any(|one| one.eq_ignore_ascii_case(target));
            if written && !listed && is_under(target, start) {
                targets.push(target.clone());
            }
        }
        Ok(targets)
    }

    /// Looks for what is there for `kind`: for its `settings`, and under names that it no longer
    /// declares, which are not read.
    ///
    /// # Errors
    /// The first refusal of Windows: what was known of that setting stays.
    pub fn load(&self, kind: &WidgetKind, settings: &BTreeSet<String>) -> io::Result<()> {
        let mut names = locked(&self.names);
        let mut former = names.remove(kind).unwrap_or_default();
        let mut found = BTreeMap::new();
        let mut result = Ok(());
        for setting in settings {
            let known = former.remove(setting);
            let known = match self.read(&self.target(kind, setting)) {
                Ok(read) => read.map(|(user, _)| Known {
                    user,
                    number: known.map_or(0, |known| known.number),
                }),
                Err(e) => {
                    result = result.and(Err(e));
                    known
                }
            };
            found.extend(known.map(|known| (setting.clone(), known)));
        }
        let start = self.prefix(kind);
        let others = match self.targets(&start) {
            Ok(targets) => {
                let ends = targets
                    .iter()
                    .filter_map(|target| target.get(start.len()..));
                ends.map(str::to_owned).collect()
            }
            Err(e) => {
                result = result.and(Err(e));
                former.keys().cloned().collect::<Vec<_>>()
            }
        };
        for other in others {
            if !settings.iter().any(|one| one.eq_ignore_ascii_case(&other)) {
                let number = former.get(&other).map_or(0, |known| known.number);
                let user = String::new();
                found.insert(other, Known { user, number });
            }
        }
        names.insert(kind.clone(), found);
        result
    }

    /// Gives `tell` the settings of `kind` that have something, before anything else changes.
    pub fn tell_filled<T>(&self, kind: &WidgetKind, tell: impl FnOnce(BTreeSet<String>) -> T) -> T {
        let names = locked(&self.names);
        let known = names.get(kind).into_iter().flat_map(BTreeMap::keys);
        tell(known.cloned().collect())
    }

    /// The names of the accounts of `kind` signed in to. A key has none.
    pub fn accounts(&self, kind: &WidgetKind) -> BTreeMap<String, String> {
        let names = locked(&self.names);
        let known = names.get(kind).into_iter().flatten();
        known
            .filter(|(_, known)| !known.user.is_empty())
            .map(|(setting, known)| (setting.clone(), known.user.clone()))
            .collect()
    }

    /// The secrets of `kind` for `settings`, to give to its program.
    ///
    /// # Errors
    /// When Windows refuses one: that is not the same as none.
    pub fn secrets(&self, kind: &WidgetKind, settings: &BTreeSet<String>) -> io::Result<Told> {
        let names = locked(&self.names);
        let mut told = Told::default();
        for setting in settings {
            let read = self.read(&self.target(kind, setting))?;
            let Some(secret) = read.and_then(|(_, secret)| Secret::new(secret).ok()) else {
                continue;
            };
            told.secrets.insert(setting.clone(), secret);
            let known = names.get(kind).and_then(|known| known.get(setting));
            let number = known.map(|known| (setting.clone(), known.number));
            told.numbers.extend(number);
        }
        Ok(told)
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
        let key = Known {
            user: String::new(),
            number: 0,
        };
        self.write(&mut names, kind, setting, key, secret)?;
        Ok(true)
    }

    fn write(
        &self,
        names: &mut Names,
        kind: &WidgetKind,
        setting: &str,
        known: Known,
        secret: &Secret,
    ) -> io::Result<()> {
        let target = self.target(kind, setting);
        self.store.write(&target, &known.user, secret.expose())?;
        self.took(kind, &target, Some((known.user.clone(), secret.clone())));
        let all = names.entry(kind.clone()).or_default();
        all.insert(setting.to_owned(), known);
        Ok(())
    }

    /// Deletes a key, or an account's secret, and ends the sign-in to that account.
    ///
    /// # Errors
    /// When Windows refuses: it is still there.
    pub fn remove(&self, kind: &WidgetKind, setting: &str) -> io::Result<()> {
        let mut names = locked(&self.names);
        {
            // Let go before the store works.
            let waiting = &mut locked(&self.signing).1;
            if waiting.get(kind).is_some_and(|one| one.setting == setting) {
                waiting.remove(kind);
            }
        }
        self.delete(&mut names, kind, setting)
    }

    fn delete(&self, names: &mut Names, kind: &WidgetKind, setting: &str) -> io::Result<()> {
        let target = self.target(kind, setting);
        self.store.delete(&target)?;
        self.took(kind, &target, None);
        if let Some(known) = names.get_mut(kind) {
            known.remove(setting);
        }
        Ok(())
    }

    /// Begins a sign-in to the account `setting`, and returns its number; `None` while another
    /// one of the widget waits.
    pub fn begin(&self, kind: &WidgetKind, setting: &str) -> Option<u64> {
        let mut signing = locked(&self.signing);
        let (last, waiting) = &mut *signing;
        if waiting.contains_key(kind) {
            return None;
        }
        *last += 1;
        let one = Signing {
            number: *last,
            setting: setting.to_owned(),
            newer: None,
        };
        waiting.insert(kind.clone(), one);
        Some(*last)
    }

    /// Ends the sign-in `number`, if it is still wanted.
    pub fn end(&self, kind: &WidgetKind, number: u64) {
        self.ended(kind, number);
    }

    fn ended(&self, kind: &WidgetKind, number: u64) -> Option<Signing> {
        let waiting = &mut locked(&self.signing).1;
        let wanted = waiting.get(kind)?.number == number;
        wanted.then(|| waiting.remove(kind)).flatten()
    }

    /// Ends the sign-in of `kind`, whose answer will not be kept.
    pub fn give_up(&self, kind: &WidgetKind) {
        locked(&self.signing).1.remove(kind);
    }

    /// Keeps what the sign-in `number` gave, if nothing ended it and the widget is `allowed`;
    /// returns whether it was.
    ///
    /// # Errors
    /// When Windows refuses.
    pub fn keep(
        &self,
        kind: &WidgetKind,
        number: u64,
        setting: &str,
        signed: &SignedIn,
        allowed: impl FnOnce() -> bool,
    ) -> io::Result<bool> {
        let mut names = locked(&self.names);
        let Some(one) = self.ended(kind, number).filter(|_| allowed()) else {
            return Ok(false);
        };
        let account = Known {
            user: signed.label.clone(),
            number,
        };
        match &one.newer {
            Some(None) => self.delete(&mut names, kind, setting)?,
            Some(Some(newer)) => self.write(&mut names, kind, setting, account, newer)?,
            None => self.write(&mut names, kind, setting, account, &signed.secret)?,
        }
        Ok(true)
    }

    /// Replaces the secret of an account with the program's, or signs out for `None`, if the
    /// widget is `agreed` to. Only for the sign-in `number`: a late one would undo what the
    /// person did since. Returns whether what the settings show changed.
    ///
    /// # Errors
    /// When Windows refuses.
    pub fn renew(
        &self,
        kind: &WidgetKind,
        setting: &str,
        number: u64,
        secret: Option<&Secret>,
        agreed: impl FnOnce() -> bool,
    ) -> io::Result<bool> {
        let mut names = locked(&self.names);
        if !agreed() {
            return Ok(false);
        }
        if let Some(one) = locked(&self.signing).1.get_mut(kind) {
            if one.number == number && one.setting == setting {
                one.newer = Some(secret.cloned());
                return Ok(false);
            }
        }
        let known = names.get(kind).and_then(|known| known.get(setting));
        let Some(known) = known.filter(|known| known.number == number).cloned() else {
            return Ok(false);
        };
        if let Some(secret) = secret {
            self.write(&mut names, kind, setting, known, secret)?;
            return Ok(false);
        }
        self.delete(&mut names, kind, setting)?;
        Ok(true)
    }

    /// Has `allow` give `kind` its agreement. One that has none yet, not `agreed`, first loses
    /// what is left under its name: it may be another widget's. Both are one change: `agreed`
    /// is asked, and `allow` runs, before anything else is kept or deleted. Once it is `agreed`
    /// to, it is no longer listed as left: the next start would delete its new keys if the
    /// settings were lost. The checks of what was just deleted go on.
    ///
    /// # Errors
    /// When Windows refuses to delete it; nothing is allowed.
    pub fn admit<T>(
        &self,
        kind: &WidgetKind,
        agreed: impl Fn() -> bool,
        allow: impl FnOnce() -> T,
    ) -> io::Result<T> {
        let mut names = locked(&self.names);
        if !agreed() {
            self.erase_in(&mut names, kind)?;
        }
        let allowed = allow();
        if agreed() {
            locked(&self.changes).erased.remove(kind);
            self.left.set(kind, false);
        }
        Ok(allowed)
    }

    /// Has `withdraw` take away the agreement of `kind`, then deletes all there is for it,
    /// whatever its `widget.json` says, and ends its sign-in.
    ///
    /// # Errors
    /// The first refusal of Windows; the rest is deleted all the same, and [`Vault::sweep`]
    /// tries again at the next start.
    pub fn erase(&self, kind: &WidgetKind, withdraw: impl FnOnce()) -> io::Result<()> {
        let mut names = locked(&self.names);
        // Listed first: Berth may be killed before anything is deleted.
        self.left.set(kind, true);
        withdraw();
        self.erase_in(&mut names, kind)
    }

    fn erase_in(&self, names: &mut Names, kind: &WidgetKind) -> io::Result<()> {
        self.give_up(kind);
        let start = self.prefix(kind);
        let targets = self.targets(&start);
        // Whatever Windows answers from here on, no key of it is written again.
        let made = |change: &Change| change.written.is_none() || change.kind != *kind;
        locked(&self.changes).made.retain(|_, change| made(change));
        let targets = targets?;
        let mut result = Ok(());
        let mut kept = BTreeSet::new();
        for target in &targets {
            match self.store.delete(target) {
                Ok(()) => self.took(kind, target, None),
                Err(e) => {
                    kept.extend(target.get(start.len()..).map(str::to_lowercase));
                    result = result.and(Err(e));
                }
            }
        }
        if let Some(known) = names.get_mut(kind) {
            known.retain(|setting, _| kept.contains(&setting.to_lowercase()));
        }
        let mut changes = locked(&self.changes);
        let waits = changes.made.values().any(|change| change.kind == *kind);
        if result.is_ok() && waits {
            changes.erased.insert(kind.clone());
        } else {
            changes.erased.remove(kind);
        }
        self.left.set(kind, waits || result.is_err());
        result
    }

    /// Tries again to delete what Windows refused to, and returns the widgets concerned, each
    /// with what it answered. One that is `agreed` to by now keeps its own.
    pub fn sweep(&self, agreed: impl Fn(&WidgetKind) -> bool) -> Vec<(WidgetKind, io::Result<()>)> {
        let mut names = locked(&self.names);
        let mut swept = Vec::new();
        for kind in self.left.all() {
            if agreed(&kind) {
                self.left.set(&kind, false);
            } else {
                let erased = self.erase_in(&mut names, &kind);
                swept.push((kind, erased));
            }
        }
        swept
    }
}

#[cfg(test)]
mod tests;
