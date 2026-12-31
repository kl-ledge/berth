use std::fs;
use std::path::Path;
use std::sync::mpsc::channel;

use berth_core::external::secret::Secrets;
use berth_core::external::{wire, Values};

use super::*;

const MANIFEST: &str = r#"{ "format": 4, "id": "jeu", "name": "Jeu", "description": "D.", "sizes": ["small"], "program": "a.ps1" }"#;

/// Longest wait for PowerShell, which a busy computer starts slowly.
const PATIENCE: Duration = Duration::from_secs(60);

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
        data: base.join("l'été").join("données"),
        talk: Arc::new(Talk::new(base.join("jeu.log"), channel().0)),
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
    let failed = thread::scope(|scope| {
        scope.spawn(|| {
            while !job.copy.exists() {
                thread::yield_now();
            }
            job.gate.withdraw();
        });
        launch(&job).err()
    });
    assert!(matches!(failed, Some(Failed::ThisTime)));
    assert!(!job.copy.exists(), "the copy is deleted");
    assert!(!ran.exists());
}

/// Says where it was told to keep files, on a line that ends with `\r\n`, until its input ends.
/// Its text is ASCII: Windows PowerShell reads a script without a mark in the old code page.
const ECHO: &str = r#"
while ($null -ne ($line = [Console]::In.ReadLine())) {
  $told = $line | ConvertFrom-Json
  $data = @{ dir = $told.dataDir; there = (Test-Path -LiteralPath $told.dataDir) }
  $said = @{ type = 'data'; data = $data } | ConvertTo-Json -Compress
  [Console]::Out.WriteLine($said)
}
[Console]::Error.WriteLine('fin')
exit 7
"#;

/// Starts `job`, and returns what the machine is told of it.
fn started(job: Job) -> (Running, Receiver<Msg>) {
    let (tell, told) = channel();
    follow(job, launch, &tell);
    match told.recv_timeout(PATIENCE).expect("it says how it went") {
        Msg::Launched {
            result: Ok(running),
            ..
        } => (running, told),
        _ => panic!("it did not start, or was gone before it was there"),
    }
}

fn until<T>(mut look: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + PATIENCE;
    loop {
        if let Some(seen) = look() {
            return seen;
        }
        assert!(Instant::now() < deadline, "nothing came");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_script_hears_and_answers_with_accents_and_ends_with_its_input() {
    let base = tempfile::tempdir().unwrap();
    let job = job(base.path(), ECHO);
    let (talk, data, copy) = (job.talk.clone(), job.data.clone(), job.copy.clone());
    let (mut running, told) = started(job);
    let input = running.input.take().unwrap();
    let dir = data.to_string_lossy();
    input
        .send(wire::start(&Values::new(), &Secrets::new(), &dir))
        .unwrap();
    let said = until(|| locked(&talk.data).take()).into_inner();
    assert_eq!(said, serde_json::json!({ "dir": dir, "there": true }));
    assert!(copy.join("a.ps1").is_file(), "it runs from its copy");
    assert!(told.try_recv().is_err(), "it runs as long as it may read");

    drop(input);
    let gone = told.recv_timeout(PATIENCE).expect("it ends by itself");
    assert!(matches!(
        gone,
        Msg::Exited {
            run: 1,
            missing: None,
            ..
        }
    ));
    let log = fs::read_to_string(base.path().join("jeu.log")).unwrap();
    for line in ["démarré", "fin", "arrêté (code 7)"] {
        assert!(log.lines().any(|l| l.ends_with(line)), "{line}: {log}");
    }
}

#[test]
fn a_program_that_ends_at_once_is_known_before_it_is_gone() {
    let base = tempfile::tempdir().unwrap();
    let (running, told) = started(job(base.path(), "exit 0"));
    let gone = told.recv_timeout(PATIENCE).expect("it is said to be gone");
    assert!(matches!(gone, Msg::Exited { run: 1, .. }));
    drop(running);
}

#[test]
fn a_program_that_is_killed_is_gone() {
    let base = tempfile::tempdir().unwrap();
    let (running, told) = started(job(base.path(), "Start-Sleep 600"));
    running.program.kill().unwrap();
    let gone = told.recv_timeout(PATIENCE).expect("it is said to be gone");
    assert!(matches!(gone, Msg::Exited { run: 1, .. }));
}
