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
    Vault::new(Memory::default(), "Berth/widget/".into())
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
    vault.erase(&jeu).unwrap();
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
        vault.renew(&jeu, "compte", number, new, || true).unwrap()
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
        vault.renew(&jeu, "compte", number, new, || true).unwrap()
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
        assert!(!vault.renew(&jeu, "compte", one, new, || true).unwrap());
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
    assert!(vault.admit(&jeu, false, || asked.set(true)).is_err());
    assert!(!asked.get() && vault.store.names().len() == 1);
    // Its own, already allowed: they stay.
    vault.admit(&jeu, true, || asked.set(true)).unwrap();
    assert!(asked.get() && vault.store.names().len() == 1);
    locked(&vault.store.refuses).clear();
    vault.admit(&jeu, false, || ()).unwrap();
    assert!(vault.store.names().is_empty());
}

#[test]
fn a_sweep_deletes_what_belongs_to_a_widget_without_agreement() {
    let (vault, jeu) = (vault(), kind("jeu"));
    let kept = [
        "Berth-dev/widget/ancien/cle",
        "Berth/mercedes",
        "Berth/widget/jeu/cle",
        "Berth/widget/pas un widget",
    ];
    let gone = ["Berth/widget/ancien/cle", "berth/widget/Refus/cle"];
    for target in kept.iter().chain(&gone) {
        vault.store.write(target, "", "s").unwrap();
    }
    vault.load(&kind("ancien"), &ids(&["cle"])).unwrap();
    locked(&vault.store.refuses).push("Refus/cle");
    let swept = vault.sweep(|kind| *kind == jeu).unwrap();
    let swept: Vec<_> = swept.iter().map(|(k, r)| (k.as_str(), r.is_ok())).collect();
    assert_eq!(swept, [("ancien", true), ("refus", false)]);
    assert!(vault.filled(&kind("ancien")).is_empty());
    locked(&vault.store.refuses).clear();
    vault.sweep(|kind| *kind == jeu).unwrap();
    assert_eq!(vault.store.names(), kept);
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
    let vault = Vault::new(Loose(Memory::default()), "Berth/widget/".into());
    let others = ["Berth/mercedes", "Berth/widget/jeu-2/cle"];
    for target in others.iter().chain(&["berth/widget/JEU/cle"]) {
        vault.store.write(target, "", "s").unwrap();
    }
    vault.erase(&kind("jeu")).unwrap();
    assert_eq!(vault.store.0.names(), others);
    vault.sweep(|_| false).unwrap();
    assert_eq!(vault.store.0.names(), ["Berth/mercedes"]);
}
