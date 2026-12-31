use std::cell::Cell;

use super::*;

/// A Credential Manager in memory, without case as Windows'.
#[derive(Default)]
struct Memory {
    kept: Mutex<BTreeMap<String, (String, String, String)>>,
    refuses: Mutex<Vec<&'static str>>,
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
        let kept = locked(&self.kept);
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
        let prefix = prefix.to_lowercase();
        let kept = locked(&self.kept);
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
    Vault::new(Memory::default())
}

#[test]
fn a_key_is_kept_under_its_widgets_name_and_read_back() {
    let (vault, jeu) = (vault(), kind("jeu"));
    assert!(vault.set(&jeu, "cle", &secret("s3cret"), || true).unwrap());
    assert_eq!(vault.store.names(), ["Berth/widget/jeu/cle"]);
    assert_eq!(vault.filled(&jeu), ids(&["cle"]));
    let read = vault.secrets(&jeu, &ids(&["cle", "compte"]));
    assert_eq!(read.len(), 1);
    assert_eq!(read["cle"].expose(), "s3cret");
    // Only its own.
    assert!(vault.secrets(&kind("autre"), &ids(&["cle"])).is_empty());
    vault.remove(&jeu, "cle").unwrap();
    assert!(vault.store.names().is_empty() && vault.filled(&jeu).is_empty());
}

#[test]
fn nothing_is_kept_without_the_agreement() {
    let (vault, jeu) = (vault(), kind("jeu"));
    assert!(!vault.set(&jeu, "cle", &secret("s3cret"), || false).unwrap());
    let one = vault.begin(&jeu).unwrap();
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
    vault.load(&jeu, &ids(&["cle", "compte"]));
    assert_eq!(vault.filled(&jeu), ids(&["compte"]));
    assert_eq!(vault.accounts(&jeu)["compte"], "moi");
    // A key has no name to show.
    vault.set(&jeu, "cle", &secret("s"), || true).unwrap();
    assert_eq!(vault.accounts(&jeu).len(), 1);
}

#[test]
fn a_sign_in_is_kept_only_if_nothing_ended_it() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let one = vault.begin(&jeu).unwrap();
    assert!(vault.begin(&jeu).is_none(), "one at a time");
    assert!(vault.begin(&kind("autre")).is_some());
    // The page is closed, then opened again.
    vault.give_up(&jeu);
    let two = vault.begin(&jeu).unwrap();
    assert!(!vault
        .keep(&jeu, one, "compte", &signed("one"), || true)
        .unwrap());
    assert!(vault.store.names().is_empty());
    assert!(vault.begin(&jeu).is_none(), "the second still waits");
    assert!(vault
        .keep(&jeu, two, "compte", &signed("two"), || true)
        .unwrap());
    assert_eq!(vault.accounts(&jeu)["compte"], "moi@exemple.be");
    // One that failed leaves the place to the next, and only its own.
    let three = vault.begin(&jeu).unwrap();
    vault.end(&jeu, two);
    assert!(vault.begin(&jeu).is_none());
    vault.end(&jeu, three);
    assert!(vault.begin(&jeu).is_some());
}

#[test]
fn an_answer_after_the_widget_was_erased_is_not_kept() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let one = vault.begin(&jeu).unwrap();
    vault.erase(&jeu).unwrap();
    assert!(!vault
        .keep(&jeu, one, "compte", &signed("s"), || true)
        .unwrap());
    assert!(vault.store.names().is_empty());
}

#[test]
fn the_program_only_replaces_the_secret_of_an_account_signed_in() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let renew = |text: Option<&str>| {
        let new = text.map(secret);
        vault.renew(&jeu, "compte", new.as_ref(), || true).unwrap()
    };
    assert!(
        !renew(Some("late")),
        "not signed in, or signed out meanwhile"
    );
    assert!(vault.store.names().is_empty());
    let one = vault.begin(&jeu).unwrap();
    vault
        .keep(&jeu, one, "compte", &signed("old"), || true)
        .unwrap();
    assert!(!renew(Some("new")), "what the settings show is the same");
    let read = vault.secrets(&jeu, &ids(&["compte"]));
    assert_eq!(read["compte"].expose(), "new");
    assert_eq!(vault.accounts(&jeu)["compte"], "moi@exemple.be");
    let forbidden = vault.renew(&jeu, "compte", None, || false).unwrap();
    assert!(!forbidden && vault.filled(&jeu).len() == 1);
    assert!(renew(None), "signed out");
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
    assert!(vault.erase(&jeu).is_err());
    assert_eq!(vault.filled(&jeu), ids(&["cle"]), "the rest is gone");
    locked(&vault.store.refuses).clear();
    vault.erase(&jeu).unwrap();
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
