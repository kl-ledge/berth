use std::fs;
use std::path::Path;
use std::sync::mpsc::channel;

use super::*;

const MANIFEST: &str = r#"{ "format": 4, "id": "jeu", "name": "Jeu", "description": "D.", "sizes": ["small"], "program": "a.ps1" }"#;

/// The start of a widget whose program is `script`, in `base` and nowhere else.
fn job(base: &Path, script: &str) -> Job {
    let from = base.join("l'été").join("jeu");
    fs::create_dir_all(&from).unwrap();
    for (name, text) in [
        ("widget.json", MANIFEST),
        ("view.js", "1"),
        ("a.ps1", script),
    ] {
        fs::write(from.join(name), text).unwrap();
    }
    Job {
        kind: WidgetKind::parse("jeu").unwrap(),
        run: 1,
        agreed: Access {
            program: Some("a.ps1".into()),
            ..Access::default()
        },
        gate: Arc::default(),
        from,
        copy: base.join("l'été").join("run"),
        talk: Arc::new(Talk::new(base.join("jeu.log"))),
    }
}

#[test]
fn an_agreement_withdrawn_during_the_copy_starts_nothing() {
    let base = tempfile::tempdir().unwrap();
    let ran = base.path().join("ran");
    let job = job(
        base.path(),
        "New-Item (Join-Path $PSScriptRoot '..\\..\\ran')",
    );
    for n in 0..3_000 {
        fs::write(job.from.join(format!("{n}.txt")), "x").unwrap();
    }
    let (tell, told) = channel();
    let failed = thread::scope(|scope| {
        scope.spawn(|| {
            while !job.copy.exists() {
                thread::yield_now();
            }
            job.gate.withdraw();
        });
        launch(&job, &tell).err()
    });
    assert!(matches!(failed, Some(Failed::ThisTime)));
    assert!(!job.copy.exists(), "the copy is deleted");
    assert!(told.try_recv().is_err(), "nothing is waited for");
    assert!(!ran.exists());
}
