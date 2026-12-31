use berth_core::external::Access;

use super::*;

const MANIFEST: &str = r#"{ "format": 4, "id": "jeu", "name": "Jeu", "description": "D.", "sizes": ["small"], "program": "bin/a.exe" }"#;

fn agreed(program: &str) -> Access {
    Access {
        program: Some(program.into()),
        ..Access::default()
    }
}

/// `base/jeu`, a widget with `files` (name, content) beside its manifest and its program.
fn widget(base: &Path, files: &[(&str, &str)]) -> PathBuf {
    let folder = base.join("jeu");
    let own = [
        ("widget.json", MANIFEST),
        ("view.js", "1"),
        ("bin/a.exe", "MZ"),
    ];
    for (name, content) in own.iter().chain(files) {
        let path = folder.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    folder
}

/// Makes `link` lead to the folder `target`; a junction on Windows, which needs no right.
fn link(link: &Path, target: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    assert!(std::process::Command::new("cmd")
        .args(["/d", "/c", "mklink", "/J"])
        .args([link, target])
        .output()
        .unwrap()
        .status
        .success());
}

#[test]
fn the_program_runs_from_a_copy_of_the_whole_folder() {
    let base = tempfile::tempdir().unwrap();
    let from = widget(base.path(), &[("img/a.png", "x")]);
    let to = base.path().join("run").join("jeu").join("1");
    let program = make(&from, &to, "jeu", &agreed("bin/a.exe")).unwrap();
    assert_eq!(program.path, "bin/a.exe");
    assert_eq!(fs::read_to_string(to.join("bin/a.exe")).unwrap(), "MZ");
    assert_eq!(fs::read_to_string(to.join("img/a.png")).unwrap(), "x");
}

#[test]
fn links_and_names_with_a_dot_are_left_out() {
    let base = tempfile::tempdir().unwrap();
    let away = base.path().join("away");
    fs::create_dir(&away).unwrap();
    fs::write(away.join("secret.txt"), "s").unwrap();
    let from = widget(base.path(), &[(".git/config", "x"), ("img/.cache", "x")]);
    link(&from.join("away"), &away);
    let to = base.path().join("to");
    make(&from, &to, "jeu", &agreed("bin/a.exe")).unwrap();
    assert!(to.join("img").is_dir());
    for left in ["away", ".git", "img/.cache"] {
        assert!(!to.join(left).exists(), "{left}");
    }
}

#[test]
fn what_the_copy_declares_has_to_be_agreed_to() {
    let base = tempfile::tempdir().unwrap();
    let from = widget(base.path(), &[]);
    let to = base.path().join("to");
    let refused = make(&from, &to, "jeu", &agreed("b.exe"));
    assert!(matches!(refused, Err(Refused::NotAgreed)));
    assert!(!to.exists(), "nothing is left");
}

#[test]
fn a_folder_too_large_or_without_its_program_is_refused() {
    let base = tempfile::tempdir().unwrap();
    let from = widget(base.path(), &[("large", "")]);
    let to = base.path().join("to");
    let large = fs::File::options().write(true).open(from.join("large"));
    large.unwrap().set_len(MAX_BYTES).unwrap();
    let refused = make(&from, &to, "jeu", &agreed("bin/a.exe"));
    assert!(matches!(refused, Err(Refused::TooLarge)));
    assert!(!to.exists());

    fs::remove_file(from.join("large")).unwrap();
    fs::remove_file(from.join("bin/a.exe")).unwrap();
    let refused = make(&from, &to, "jeu", &agreed("bin/a.exe"));
    let Err(Refused::Widget(line)) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(line, "a.exe est absent.");
}
