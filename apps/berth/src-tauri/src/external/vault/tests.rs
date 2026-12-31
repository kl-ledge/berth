use std::cell::Cell;

use super::*;

/// By name in lower case: the name, the user name and the secret.
type Kept = BTreeMap<String, (String, String, String)>;

/// A Credential Manager in memory, without case as Windows'.
struct Memory {
    kept: Mutex<Kept>,
    /// What it still gives and lists, when it is late.
    before: Mutex<Option<Kept>>,
    refuses: Mutex<Vec<&'static str>>,
    /// Where the list of what it refused to delete is.
    folder: tempfile::TempDir,
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            kept: Mutex::default(),
            before: Mutex::default(),
            refuses: Mutex::default(),
            folder: tempfile::tempdir().unwrap(),
        }
    }
}

impl Memory {
    fn check(&self, target: &str) -> io::Result<()> {
        if locked(&self.refuses)
            .iter()
            .any(|end| target.ends_with(end))
        {
            return Err(io::Error::other("refused"));
        }
        Ok(())
    }

    /// From now on it takes changes, but gives and lists what there is now.
    fn is_late(&self) {
        *locked(&self.before) = Some(locked(&self.kept).clone());
    }

    fn is_on_time(&self) {
        *locked(&self.before) = None;
    }

    /// What it gives and lists.
    fn seen(&self) -> Kept {
        let before = locked(&self.before).clone();
        before.unwrap_or_else(|| locked(&self.kept).clone())
    }

    fn names(&self) -> Vec<String> {
        locked(&self.kept)
            .values()
            .map(|(name, ..)| name.clone())
            .collect()
    }
}

impl Store for Memory {
    fn read(&self, target: &str) -> io::Result<Option<(String, String)>> {
        self.check(target)?;
        let kept = self.seen();
        let one = kept.get(&target.to_lowercase());
        Ok(one.map(|(_, user, secret)| (user.clone(), secret.clone())))
    }

    fn write(&self, target: &str, user: &str, secret: &str) -> io::Result<()> {
        self.check(target)?;
        let one = (target.to_owned(), user.to_owned(), secret.to_owned());
        locked(&self.kept).insert(target.to_lowercase(), one);
        Ok(())
    }

    fn delete(&self, target: &str) -> io::Result<()> {
        self.check(target)?;
        locked(&self.kept).remove(&target.to_lowercase());
        Ok(())
    }

    fn targets(&self, prefix: &str) -> io::Result<Vec<String>> {
        self.check(prefix)?;
        let prefix = prefix.to_lowercase();
        let kept = self.seen();
        let found = kept.iter().filter(|(key, _)| key.starts_with(&prefix));
        Ok(found.map(|(_, (name, ..))| name.clone()).collect())
    }
}

fn kind(id: &str) -> WidgetKind {
    WidgetKind::parse(id).unwrap()
}

fn secret(text: &str) -> Secret {
    Secret::new(text.into()).unwrap()
}

fn signed(text: &str) -> SignedIn {
    SignedIn {
        secret: secret(text),
        label: "moi@exemple.be".into(),
    }
}

fn ids(all: &[&str]) -> BTreeSet<String> {
    all.iter().map(|&id| id.to_owned()).collect()
}

impl Vault<Memory> {
    fn filled(&self, kind: &WidgetKind) -> BTreeSet<String> {
        self.tell_filled(kind, |filled| filled)
    }
}

fn vault() -> Vault<Memory> {
    again(Memory::default())
}

/// The vault of the next start of Berth, on what `store` holds.
fn again(store: Memory) -> Vault<Memory> {
    let left = Left::new(store.folder.path().join("left.json"));
    Vault::new(store, "Berth/widget/".into(), left)
}

/// The account's secret, as its program is told, and the number of its sign-in.
fn told(vault: &Vault<Memory>, kind: &WidgetKind) -> (String, u64) {
    let told = vault.secrets(kind, &ids(&["compte"])).unwrap();
    let secret = told.secrets["compte"].expose().to_owned();
    (secret, told.numbers["compte"])
}

#[test]
fn a_key_is_kept_under_its_widgets_name_and_read_back() {
    let (vault, jeu) = (vault(), kind("jeu"));
    assert!(vault.set(&jeu, "cle", &secret("s3cret"), || true).unwrap());
    assert_eq!(vault.store.names(), ["Berth/widget/jeu/cle"]);
    assert_eq!(vault.filled(&jeu), ids(&["cle"]));
    let read = vault
        .secrets(&jeu, &ids(&["cle", "compte"]))
        .unwrap()
        .secrets;
    assert_eq!(read.len(), 1);
    assert_eq!(read["cle"].expose(), "s3cret");
    // Only its own.
    let other = vault.secrets(&kind("autre"), &ids(&["cle"])).unwrap();
    assert!(other.secrets.is_empty());
    vault.remove(&jeu, "cle").unwrap();
    assert!(vault.store.names().is_empty() && vault.filled(&jeu).is_empty());
}

#[test]
fn nothing_is_kept_without_the_agreement() {
    let (vault, jeu) = (vault(), kind("jeu"));
    assert!(!vault.set(&jeu, "cle", &secret("s3cret"), || false).unwrap());
    let one = vault.begin(&jeu, "compte").unwrap();
    assert!(!vault
        .keep(&jeu, one, "compte", &signed("s3cret"), || false)
        .unwrap());
    assert!(vault.store.names().is_empty() && vault.filled(&jeu).is_empty());
}

#[test]
fn what_an_earlier_berth_kept_is_found() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault
        .store
        .write("Berth/widget/jeu/compte", "moi", "s")
        .unwrap();
    assert!(vault.filled(&jeu).is_empty());
    vault.load(&jeu, &ids(&["cle", "compte"])).unwrap();
    assert_eq!(vault.filled(&jeu), ids(&["compte"]));
    assert_eq!(vault.accounts(&jeu)["compte"], "moi");
    // A key has no name to show.
    vault.set(&jeu, "cle", &secret("s"), || true).unwrap();
    assert_eq!(vault.accounts(&jeu).len(), 1);
}

#[test]
fn a_sign_in_is_kept_only_if_nothing_ended_it() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let one = vault.begin(&jeu, "compte").unwrap();
    assert!(vault.begin(&jeu, "compte").is_none(), "one at a time");
    assert!(vault.begin(&kind("autre"), "compte").is_some());
    // The page is closed, then opened again.
    vault.give_up(&jeu);
    let two = vault.begin(&jeu, "compte").unwrap();
    assert!(!vault
        .keep(&jeu, one, "compte", &signed("one"), || true)
        .unwrap());
    assert!(vault.store.names().is_empty());
    assert!(
        vault.begin(&jeu, "compte").is_none(),
        "the second still waits"
    );
    assert!(vault
        .keep(&jeu, two, "compte", &signed("two"), || true)
        .unwrap());
    assert_eq!(vault.accounts(&jeu)["compte"], "moi@exemple.be");
    // One that failed leaves the place to the next, and only its own.
    let three = vault.begin(&jeu, "compte").unwrap();
    vault.end(&jeu, two);
    assert!(vault.begin(&jeu, "compte").is_none());
    vault.end(&jeu, three);
    assert!(vault.begin(&jeu, "compte").is_some());
}

#[test]
fn an_answer_after_the_widget_was_erased_is_not_kept() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let one = vault.begin(&jeu, "compte").unwrap();
    vault.erase(&jeu, || ()).unwrap();
    assert!(!vault
        .keep(&jeu, one, "compte", &signed("s"), || true)
        .unwrap());
    assert!(vault.store.names().is_empty());
}

#[test]
fn the_program_only_replaces_the_secret_of_an_account_signed_in() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let renew = |number: u64, text: Option<&str>| {
        let new = text.map(secret);
        vault
            .renew(&jeu, "compte", number, new.as_ref(), || true)
            .unwrap()
    };
    assert!(
        !renew(0, Some("late")),
        "not signed in, or signed out meanwhile"
    );
    assert!(vault.store.names().is_empty());
    let one = vault.begin(&jeu, "compte").unwrap();
    vault
        .keep(&jeu, one, "compte", &signed("old"), || true)
        .unwrap();
    assert!(
        !renew(one, Some("new")),
        "what the settings show is the same"
    );
    assert_eq!(told(&vault, &jeu), ("new".to_owned(), one));
    assert_eq!(vault.accounts(&jeu)["compte"], "moi@exemple.be");
    let forbidden = vault.renew(&jeu, "compte", one, None, || false).unwrap();
    assert!(!forbidden && vault.filled(&jeu).len() == 1);
    assert!(renew(one, None), "signed out");
    assert!(vault.store.names().is_empty() && vault.filled(&jeu).is_empty());
}

#[test]
fn erasing_takes_all_of_one_widget_and_says_what_stays() {
    let (vault, jeu, other) = (vault(), kind("jeu"), kind("jeu-2"));
    let asked = Cell::new(0);
    for (kind, id) in [(&jeu, "cle"), (&jeu, "compte"), (&other, "cle")] {
        let allowed = || asked.replace(asked.get() + 1) < 9;
        assert!(vault.set(kind, id, &secret("s"), allowed).unwrap());
    }
    // Not in `widget.json` any more, or `widget.json` is broken.
    vault
        .store
        .write("Berth/widget/jeu/ancien", "", "s")
        .unwrap();
    locked(&vault.store.refuses).push("jeu/cle");
    assert!(vault.erase(&jeu, || ()).is_err());
    assert_eq!(vault.filled(&jeu), ids(&["cle"]), "the rest is gone");
    locked(&vault.store.refuses).clear();
    vault.erase(&jeu, || ()).unwrap();
    assert_eq!(vault.store.names(), ["Berth/widget/jeu-2/cle"]);
    assert_eq!(vault.filled(&other), ids(&["cle"]));
    assert!(vault.filled(&jeu).is_empty());
}

#[test]
fn a_refusal_of_windows_changes_nothing_shown() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("s"), || true).unwrap();
    locked(&vault.store.refuses).push("jeu/cle");
    assert!(vault.set(&jeu, "cle", &secret("t"), || true).is_err());
    assert!(vault.remove(&jeu, "cle").is_err());
    assert_eq!(vault.filled(&jeu), ids(&["cle"]));
}

#[test]
fn a_secret_of_a_former_sign_in_never_replaces_the_new_one() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let sign_in = |text: &str| {
        let one = vault.begin(&jeu, "compte").unwrap();
        assert!(vault
            .keep(&jeu, one, "compte", &signed(text), || true)
            .unwrap());
        one
    };
    let renew = |number: u64, text: Option<&str>| {
        let new = text.map(secret);
        vault
            .renew(&jeu, "compte", number, new.as_ref(), || true)
            .unwrap()
    };
    let former = sign_in("A");
    let now = sign_in("B");
    assert!(!renew(former, Some("A2")) && !renew(former, None));
    assert_eq!(told(&vault, &jeu), ("B".to_owned(), now));
    // A look at the folders changes nothing of it.
    vault.load(&jeu, &ids(&["compte"])).unwrap();
    assert_eq!(told(&vault, &jeu), ("B".to_owned(), now));
    // Nor signing out, then in at once.
    vault.remove(&jeu, "compte").unwrap();
    let again = sign_in("C");
    assert!(!renew(now, None) && !renew(now, Some("B2")));
    assert_eq!(told(&vault, &jeu), ("C".to_owned(), again));
}

#[test]
fn a_secret_renewed_before_its_sign_in_is_kept_is_the_one_kept() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let renewed = |text: Option<&str>| {
        let one = vault.begin(&jeu, "compte").unwrap();
        let new = text.map(secret);
        assert!(!vault
            .renew(&jeu, "compte", one, new.as_ref(), || true)
            .unwrap());
        assert!(vault
            .keep(&jeu, one, "compte", &signed("first"), || true)
            .unwrap());
        one
    };
    let one = renewed(Some("second"));
    assert_eq!(told(&vault, &jeu), ("second".to_owned(), one));
    renewed(None);
    assert!(vault.store.names().is_empty() && vault.filled(&jeu).is_empty());
}

#[test]
fn signing_out_gives_up_the_sign_in_of_that_account_only() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let one = vault.begin(&jeu, "compte").unwrap();
    vault.remove(&jeu, "cle").unwrap();
    assert!(vault.begin(&jeu, "compte").is_none(), "it still waits");
    vault.remove(&jeu, "compte").unwrap();
    assert!(!vault
        .keep(&jeu, one, "compte", &signed("s"), || true)
        .unwrap());
    assert!(vault.store.names().is_empty());
}

#[test]
fn what_windows_does_not_give_is_not_taken_for_absent() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let both = ids(&["cle", "compte"]);
    vault.set(&jeu, "cle", &secret("s"), || true).unwrap();
    settle(&vault);
    locked(&vault.store.refuses).push("jeu/cle");
    let one = vault.begin(&jeu, "compte").unwrap();
    vault
        .keep(&jeu, one, "compte", &signed("s"), || true)
        .unwrap();
    assert!(vault.load(&jeu, &both).is_err());
    assert_eq!(vault.filled(&jeu), both);
    assert!(vault.secrets(&jeu, &both).is_err());
}

#[test]
fn nothing_is_allowed_while_a_former_secret_is_left() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.store.write("Berth/widget/jeu/cle", "", "s").unwrap();
    locked(&vault.store.refuses).push("jeu/cle");
    let asked = Cell::new(false);
    let admitted = vault.admit(&jeu, || false, || asked.set(true));
    assert!(admitted.is_err());
    assert!(!asked.get() && vault.store.names().len() == 1);
    // Its own, already allowed: they stay.
    vault.admit(&jeu, || true, || asked.set(true)).unwrap();
    assert!(asked.get() && vault.store.names().len() == 1);
    locked(&vault.store.refuses).clear();
    vault.admit(&jeu, || false, || ()).unwrap();
    assert!(vault.store.names().is_empty());
}

#[test]
fn two_agreements_at_once_never_lose_a_key_typed_between_them() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let agreed = Mutex::new(false);
    let is_agreed = || *locked(&agreed);
    std::thread::scope(|scope| {
        let second = vault.admit(&jeu, is_agreed, || {
            // The second begins while the first is being given.
            let second = scope.spawn(|| vault.admit(&jeu, is_agreed, || ()));
            std::thread::sleep(std::time::Duration::from_millis(50));
            assert!(!second.is_finished(), "it waits for the first");
            *locked(&agreed) = true;
            second
        });
        second.unwrap().join().unwrap().unwrap();
        vault.set(&jeu, "cle", &secret("s"), is_agreed).unwrap();
        vault.admit(&jeu, is_agreed, || ()).unwrap();
    });
    assert_eq!(vault.filled(&jeu), ids(&["cle"]));
}

#[test]
fn a_start_deletes_only_what_windows_refused_to_delete() {
    let (vault, jeu, other) = (vault(), kind("jeu"), kind("autre"));
    for kind in [&jeu, &other] {
        vault.set(kind, "cle", &secret("s"), || true).unwrap();
    }
    locked(&vault.store.refuses).push("jeu/cle");
    vault.erase(&jeu, || ()).unwrap_err();
    // The settings were unreadable, or put back later: no widget has its agreement, twice.
    let vault = again(vault.store);
    let swept = vault.sweep(|_| false);
    assert!(swept.len() == 1 && swept[0].0 == jeu && swept[0].1.is_err());
    locked(&vault.store.refuses).clear();
    let vault = again(vault.store);
    let swept = vault.sweep(|_| false);
    assert!(swept.len() == 1 && swept[0].0 == jeu && swept[0].1.is_ok());
    settle(&vault);
    assert_eq!(vault.store.names(), ["Berth/widget/autre/cle"]);
    assert!(again(vault.store).sweep(|_| false).is_empty(), "once");
}

#[test]
fn a_widget_with_an_agreement_keeps_what_was_refused() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("s"), || true).unwrap();
    locked(&vault.store.refuses).push("jeu/cle");
    vault.erase(&jeu, || ()).unwrap_err();
    locked(&vault.store.refuses).clear();
    // The person put back settings where it is allowed.
    let vault = again(vault.store);
    assert!(vault.sweep(|_| true).is_empty());
    assert!(
        vault.sweep(|_| false).is_empty(),
        "it is its own from then on"
    );
    assert_eq!(vault.store.names(), ["Berth/widget/jeu/cle"]);
}

/// Gives every name it holds, whatever it is asked for.
struct Loose(Memory);

impl Store for Loose {
    fn read(&self, target: &str) -> io::Result<Option<(String, String)>> {
        self.0.read(target)
    }

    fn write(&self, target: &str, user: &str, secret: &str) -> io::Result<()> {
        self.0.write(target, user, secret)
    }

    fn delete(&self, target: &str) -> io::Result<()> {
        self.0.delete(target)
    }

    fn targets(&self, _: &str) -> io::Result<Vec<String>> {
        self.0.targets("")
    }
}

#[test]
fn only_what_starts_with_the_widgets_name_is_deleted() {
    let store = Loose(Memory::default());
    let left = Left::new(store.0.folder.path().join("left.json"));
    let vault = Vault::new(store, "Berth/widget/".into(), left);
    let others = ["Berth/mercedes", "Berth/widget/jeu-2/cle"];
    for target in others.iter().chain(&["berth/widget/JEU/cle"]) {
        vault.store.write(target, "", "s").unwrap();
    }
    vault.erase(&kind("jeu"), || ()).unwrap();
    assert_eq!(vault.store.0.names(), others);
}

#[test]
fn berth_killed_as_an_agreement_is_withdrawn_deletes_at_its_next_start() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("s"), || true).unwrap();
    let list = || Left::new(vault.store.folder.path().join("left.json")).all();
    let mut listed = false;
    vault
        .erase(&jeu, || listed = list().contains(&jeu))
        .unwrap();
    assert!(
        listed,
        "before the settings are written without the agreement"
    );
    settle(&vault);
    assert!(list().is_empty());
    vault.erase(&jeu, || ()).unwrap();
    assert!(list().is_empty(), "nothing was there");
}

#[test]
fn what_the_widget_no_longer_declares_is_known_to_be_there() {
    let (vault, jeu) = (vault(), kind("jeu"));
    for target in ["jeu/ancien", "jeu/Cle", "jeu-2/autre"] {
        let target = format!("Berth/widget/{target}");
        vault.store.write(&target, "moi", "s").unwrap();
    }
    vault.load(&jeu, &ids(&["cle"])).unwrap();
    // One is the declared key, which Windows finds whatever the case.
    assert_eq!(vault.filled(&jeu), ids(&["ancien", "cle"]));
    // No page has a line for it: its name is not given.
    assert_eq!(vault.accounts(&jeu).len(), 1);
    vault.load(&jeu, &ids(&[])).unwrap();
    assert_eq!(vault.filled(&jeu), ids(&["Cle", "ancien"]));
    vault.erase(&jeu, || ()).unwrap();
    assert!(vault.filled(&jeu).is_empty());
}

#[test]
fn what_was_there_stays_known_while_windows_gives_no_list() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("s"), || true).unwrap();
    locked(&vault.store.refuses).push("jeu/");
    assert!(vault.load(&jeu, &ids(&[])).is_err());
    assert_eq!(vault.filled(&jeu), ids(&["cle"]));
}

#[test]
fn a_program_is_told_the_new_key_even_while_windows_gives_the_former() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let given = |vault: &Vault<Memory>| {
        let told = vault.secrets(&jeu, &ids(&["cle"])).unwrap();
        told.secrets.get("cle").map(|one| one.expose().to_owned())
    };
    vault.store.is_late();
    assert!(vault.set(&jeu, "cle", &secret("a"), || true).unwrap());
    assert_eq!(vault.filled(&jeu), ids(&["cle"]), "it can be deleted");
    assert_eq!(given(&vault).as_deref(), Some("a"));
    vault.load(&jeu, &ids(&["cle"])).unwrap();
    assert_eq!(vault.filled(&jeu), ids(&["cle"]));

    vault.store.is_on_time();
    vault.store.is_late();
    vault.set(&jeu, "cle", &secret("b"), || true).unwrap();
    assert_eq!(given(&vault).as_deref(), Some("b"));
    vault.remove(&jeu, "cle").unwrap();
    assert_eq!(given(&vault), None, "deleted");
    vault.load(&jeu, &ids(&["cle"])).unwrap();
    vault.load(&jeu, &ids(&[])).unwrap();
    assert!(vault.filled(&jeu).is_empty());

    // Once the checks found the new state there, what it says is what counts.
    vault.store.is_on_time();
    settle(&vault);
    assert_eq!(given(&vault), None);
    vault.store.write("Berth/widget/jeu/cle", "", "c").unwrap();
    assert_eq!(given(&vault).as_deref(), Some("c"));
}

#[test]
fn an_account_whose_secret_windows_gives_late_keeps_its_name() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.store.is_late();
    let one = vault.begin(&jeu, "compte").unwrap();
    let kept = vault.keep(&jeu, one, "compte", &signed("a"), || true);
    assert!(kept.unwrap());
    vault.load(&jeu, &ids(&["compte"])).unwrap();
    assert_eq!(vault.accounts(&jeu)["compte"], "moi@exemple.be");
    vault
        .renew(&jeu, "compte", one, Some(&secret("b")), || true)
        .unwrap();
    assert_eq!(told(&vault, &jeu), ("b".into(), one));
}

#[test]
fn erasing_takes_what_windows_does_not_list_yet() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault
        .set(&kind("jeu-2"), "cle", &secret("a"), || true)
        .unwrap();
    vault.store.is_late();
    vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
    vault.erase(&jeu, || ()).unwrap();
    assert_eq!(vault.store.names(), ["Berth/widget/jeu-2/cle"]);
    assert!(vault
        .secrets(&jeu, &ids(&["cle"]))
        .unwrap()
        .secrets
        .is_empty());
}

/// A store that says when it begins to delete, and ends when told to.
struct Busy {
    begins: std::sync::mpsc::Sender<()>,
    ends: Mutex<std::sync::mpsc::Receiver<()>>,
}

impl Store for Busy {
    fn read(&self, _: &str) -> io::Result<Option<(String, String)>> {
        Ok(None)
    }

    fn write(&self, _: &str, _: &str, _: &str) -> io::Result<()> {
        Ok(())
    }

    fn delete(&self, _: &str) -> io::Result<()> {
        self.begins.send(()).unwrap();
        locked(&self.ends).recv().unwrap();
        Ok(())
    }

    fn targets(&self, _: &str) -> io::Result<Vec<String>> {
        Ok(Vec::new())
    }
}

#[test]
fn a_sign_in_can_be_given_up_while_windows_deletes() {
    let folder = tempfile::tempdir().unwrap();
    let (begins, begun) = std::sync::mpsc::channel();
    let (end, ends) = std::sync::mpsc::channel();
    let ends = Mutex::new(ends);
    let left = Left::new(folder.path().join("left.json"));
    let vault = Vault::new(Busy { begins, ends }, "Berth/widget/".into(), left);
    let free = std::thread::scope(|scope| {
        scope.spawn(|| vault.remove(&kind("jeu"), "cle").unwrap());
        begun.recv().unwrap();
        let free = vault.signing.try_lock().is_ok();
        end.send(()).unwrap();
        free
    });
    assert!(free, "the main thread would wait");
}

/// All the checks, as long as there is something to check.
fn settle(vault: &Vault<Memory>) -> Checked {
    let mut all = Checked::default();
    for _ in 0..100 {
        let one = vault.check();
        all.again += one.again;
        all.lost += one.lost;
        if !one.more {
            return all;
        }
    }
    panic!("it never ends");
}

const CLE: &str = "Berth/widget/jeu/cle";

#[test]
fn a_deleted_key_that_comes_back_is_deleted_again() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
    vault.remove(&jeu, "cle").unwrap();
    assert!(vault.check().more, "Windows may still lose it");
    vault.store.write(CLE, "", "a").unwrap();
    let told = vault.secrets(&jeu, &ids(&["cle"])).unwrap();
    assert!(told.secrets.is_empty());
    let checked = settle(&vault);
    assert_eq!((checked.again, checked.lost), (1, 0));
    assert!(vault.store.names().is_empty());
}

#[test]
fn a_late_check_never_deletes_a_key_typed_since() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
    vault.remove(&jeu, "cle").unwrap();
    vault.check();
    vault.set(&jeu, "cle", &secret("b"), || true).unwrap();
    assert_eq!(settle(&vault).again, 0);
    assert_eq!(vault.store.read(CLE).unwrap().unwrap().1, "b");

    // Nor after the widget was removed, installed again and allowed.
    vault.erase(&jeu, || ()).unwrap();
    vault.admit(&jeu, || false, || ()).unwrap();
    vault.set(&jeu, "cle", &secret("c"), || true).unwrap();
    assert_eq!(settle(&vault).again, 0);
    assert_eq!(vault.store.read(CLE).unwrap().unwrap().1, "c");
}

#[test]
fn a_key_that_windows_loses_is_written_again() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
    settle(&vault);
    vault.set(&jeu, "cle", &secret("b"), || true).unwrap();
    vault.store.write(CLE, "", "a").unwrap();
    assert_eq!(settle(&vault).again, 1);
    assert_eq!(vault.store.read(CLE).unwrap().unwrap().1, "b");
}

#[test]
fn a_change_that_windows_never_keeps_is_given_up() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
    settle(&vault);
    vault.store.is_late();
    vault.erase(&jeu, || ()).unwrap();
    assert_eq!(settle(&vault).lost, 1);
    assert_eq!(
        vault.left.all(),
        BTreeSet::from([jeu]),
        "the next start tries again"
    );
}

#[test]
fn an_erased_widget_stays_listed_until_windows_kept_it() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
    vault.erase(&jeu, || ()).unwrap();
    assert_eq!(vault.left.all(), BTreeSet::from([jeu]));
    settle(&vault);
    assert!(vault.left.all().is_empty());
}

#[test]
fn a_full_credential_manager_is_said_to_be_full() {
    let full = io::Error::from(io::ErrorKind::StorageFull);
    assert!(refusal(&full).contains("plein"));
    assert!(!refusal(&io::Error::other("x")).contains("plein"));
}

#[test]
fn what_windows_never_kept_is_shown_as_it_is() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
    let one = vault.begin(&jeu, "compte").unwrap();
    let kept = vault.keep(&jeu, one, "compte", &signed("a"), || true);
    assert!(kept.unwrap());
    settle(&vault);
    // Deleted, but still there: it can be deleted again.
    vault.store.is_late();
    vault.remove(&jeu, "cle").unwrap();
    vault.remove(&jeu, "compte").unwrap();
    assert!(vault.filled(&jeu).is_empty());
    assert_eq!(settle(&vault).lost, 2);
    assert_eq!(vault.filled(&jeu), ids(&["cle", "compte"]));
    assert_eq!(vault.accounts(&jeu)["compte"], "moi@exemple.be");

    // Written, but never there.
    vault.store.is_on_time();
    let other = kind("autre");
    vault.store.is_late();
    vault.set(&other, "cle", &secret("a"), || true).unwrap();
    assert_eq!(settle(&vault).lost, 1);
    assert!(vault.filled(&other).is_empty());
}

#[test]
fn a_key_that_windows_refused_to_delete_is_not_written_again() {
    for refused in ["jeu/cle", "jeu/"] {
        let (vault, jeu) = (vault(), kind("jeu"));
        vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
        locked(&vault.store.refuses).push(refused);
        vault.erase(&jeu, || ()).unwrap_err();
        locked(&vault.store.refuses).clear();
        // Deleted by hand, or lost.
        vault.store.delete(CLE).unwrap();
        settle(&vault);
        assert!(vault.store.names().is_empty(), "{refused}");
        assert_eq!(vault.left.all(), BTreeSet::from([jeu]), "{refused}");
    }
}

#[test]
fn a_widget_allowed_again_is_no_longer_listed_as_left() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
    vault.erase(&jeu, || ()).unwrap();
    let agreed = Cell::new(false);
    let allow = || agreed.set(true);
    vault.admit(&jeu, || agreed.get(), allow).unwrap();
    vault.set(&jeu, "cle", &secret("b"), || true).unwrap();
    assert!(vault.left.all().is_empty());
    vault.check();
    // Berth ends before the last check, and its settings are lost.
    let vault = again(vault.store);
    assert!(vault.sweep(|_| false).is_empty());
    assert_eq!(vault.store.read(CLE).unwrap().unwrap().1, "b");
}

#[test]
fn an_agreement_that_was_not_given_leaves_the_widget_listed() {
    let (vault, jeu) = (vault(), kind("jeu"));
    vault.set(&jeu, "cle", &secret("a"), || true).unwrap();
    vault.erase(&jeu, || ()).unwrap();
    vault.admit(&jeu, || false, || ()).unwrap();
    assert_eq!(vault.left.all(), BTreeSet::from([jeu]));
}
