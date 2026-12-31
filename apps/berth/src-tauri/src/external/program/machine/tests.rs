use std::fs;
use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::Duration;

use berth_core::external::life::State;
use berth_core::external::live::Names;
use serde_json::json;

use super::*;
use crate::external::program::launch::{follow, launch};

fn kind() -> WidgetKind {
    WidgetKind::parse("jeu").unwrap()
}

fn program(allowed: bool, revision: u32) -> ExternalProgram {
    ExternalProgram {
        kind: kind(),
        access: Access {
            program: Some("a.exe".into()),
            ..Access::default()
        },
        allowed,
        placed: true,
        revision,
        values: Values::new(),
        names: Names {
            options: ["cars".to_owned()].into(),
            info: ["last".to_owned()].into(),
        },
    }
}

fn one() -> One {
    // Nobody listens to what it says to the machine.
    One::new("jeu.log".into(), channel().0)
}

#[test]
fn a_look_tells_only_what_changed() {
    let mut one = one();
    assert_eq!(one.follow(program(false, 1), true), [Event::Wanted]);
    assert_eq!(one.follow(program(false, 1), true), []);
    assert_eq!(one.follow(program(true, 1), true), [Event::Allowed]);
    assert_eq!(one.access.program.as_deref(), Some("a.exe"));
    assert_eq!(one.follow(program(true, 2), true), [Event::FilesChanged]);
    assert_eq!(one.follow(program(true, 2), false), [Event::Unwanted]);
    assert_eq!(one.gone(), [Event::Forbidden]);
    assert_eq!(one.gone(), []);
}

#[test]
fn new_files_that_ask_for_more_end_the_program_before_anything_starts() {
    let mut one = one();
    let now = Instant::now();
    for event in one.follow(program(true, 1), true) {
        one.life.on(event, now);
    }
    one.life.on(Event::Started(1), now);
    let mut effects = Vec::new();
    for event in one.follow(program(false, 2), true) {
        effects.extend(one.life.on(event, now));
    }
    assert_eq!(effects, [Effect::Kill, Effect::Publish(State::Idle)]);
}

#[test]
fn a_widget_that_is_held_is_not_allowed() {
    let mut one = one();
    one.holds = 1;
    assert_eq!(one.follow(program(true, 1), true), [Event::Wanted]);
    one.holds = 0;
    assert_eq!(one.follow(program(true, 1), true), [Event::Allowed]);
}

#[test]
fn nothing_is_said_to_a_program_that_does_not_run() {
    let one = one();
    assert!(!one.say(wire::action(1, "a", &json!(null))));
}

#[test]
fn it_sleeps_until_it_is_told_something_unless_a_delay_is_under_way() {
    const DELAY: Duration = Duration::from_millis(100);
    let (tell, told) = channel();
    let begun = Instant::now();
    let none = next(&told, Some(begun + DELAY));
    assert!(matches!(none, Err(RecvTimeoutError::Timeout)));
    assert!(begun.elapsed() >= DELAY);
    let late = std::thread::spawn(move || {
        std::thread::sleep(3 * DELAY);
        tell.send(Msg::Look).unwrap();
    });
    let begun = Instant::now();
    assert!(matches!(next(&told, None), Ok(Msg::Look)));
    assert!(begun.elapsed() >= 2 * DELAY, "it woke up by itself");
    late.join().unwrap();
    let gone = next(&told, None);
    assert!(matches!(gone, Err(RecvTimeoutError::Disconnected)));
}

#[test]
fn a_widget_without_agreement_or_tile_or_that_runs_wakes_nobody() {
    let (mut one, now) = (one(), Instant::now());
    let follow = |one: &mut One, allowed, shown| {
        for event in one.follow(program(allowed, 1), shown) {
            one.life.on(event, now);
        }
        one.deadline(now)
    };
    assert_eq!(follow(&mut one, false, true), None, "no agreement");
    assert_eq!(follow(&mut one, true, false), None, "no tile");
    assert_eq!(follow(&mut one, true, true), None, "it starts");
    one.life.on(Event::Started(1), now);
    assert_eq!(one.deadline(now), None, "it runs");
    assert!(follow(&mut one, true, false).is_some(), "it lingers");
}

#[test]
fn data_that_comes_too_fast_wakes_the_machine_once_a_second() {
    let (tell, told) = channel();
    let mut one = One::new("jeu.log".into(), tell);
    one.allowed = true;
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut lines = wire::LineReader::default();
    let mut say = |one: &One, n: u32| {
        let line = format!("{{\"type\":\"data\",\"data\":{n}}}\r\n");
        for line in lines.push(line.as_bytes()) {
            one.talk.take(line);
        }
    };
    say(&one, 1);
    assert_eq!(one.data(start), Some(json!(1)));
    assert_eq!(one.deadline(start), None);
    for n in 2..100 {
        say(&one, n);
    }
    assert_eq!(told.try_iter().count(), 2, "one for each wait");
    assert_eq!(one.data(at(10)), None);
    assert_eq!(one.deadline(at(10)), Some(at(1000)));
    assert_eq!(one.data(at(1000)), Some(json!(99)));
    say(&one, 100);
    one.allowed = false;
    assert_eq!(one.data(at(3000)), None, "dropped with the agreement");
    assert_eq!(one.deadline(at(3000)), None);
}

#[test]
fn lists_and_lines_go_to_the_settings_once_a_second_and_leave_with_the_program() {
    let (tell, told) = channel();
    let mut one = One::new("jeu.log".into(), tell);
    one.follow(program(true, 1), true);
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut lines = wire::LineReader::default();
    let mut say = |one: &One, line: &str| {
        for line in lines.push(format!("{line}\n").as_bytes()) {
            one.talk.take(line);
        }
    };
    let info = |n: u32| format!(r#"{{"type":"info","values":{{"last":{{"text":"{n}"}}}}}}"#);
    say(
        &one,
        r#"{"type":"options","values":{"cars":[{"value":"a","label":"A"}],"else":[]}}"#,
    );
    let first = one.live(start).unwrap();
    assert_eq!(first.options.keys().collect::<Vec<_>>(), ["cars"]);
    assert_eq!(one.deadline(start), None);
    for n in 1..100 {
        say(&one, &info(n));
    }
    assert_eq!(told.try_iter().count(), 2, "one for each wait");
    assert_eq!(one.live(at(10)), None);
    assert_eq!(one.deadline(at(10)), Some(at(1000)));
    let last = one.live(at(1000)).unwrap();
    assert_eq!(
        (last.info["last"].text.as_str(), last.options.len()),
        ("99", 1)
    );

    assert!(one.forget_live(), "the settings show some");
    assert!(!one.forget_live());
    say(&one, &info(100));
    one.allowed = false;
    assert_eq!(one.live(at(3000)), None, "not without the agreement");
    assert_eq!(one.deadline(at(3000)), None);
}

/// Longest wait for PowerShell, which a busy computer starts slowly.
const PATIENCE: Duration = Duration::from_secs(60);

/// A core that the test changes, and what the machine said to the views. All its files are in
/// `base`, and its programs are real.
#[derive(Clone)]
struct Bench {
    base: Arc<tempfile::TempDir>,
    program: Arc<Mutex<ExternalProgram>>,
    states: Arc<Mutex<Vec<State>>>,
    tell: Sender<Msg>,
}

impl World for Bench {
    fn programs(&self) -> Vec<(ExternalProgram, bool)> {
        vec![(locked(&self.program).clone(), true)]
    }

    fn places(&self, _: &WidgetKind) -> Places {
        let at = |name: &str| self.base.path().join(name);
        Places {
            from: at("jeu"),
            copies: at("copies"),
            data: at("data"),
            log: at("jeu.log"),
        }
    }

    fn start(&self, job: Job, tell: Sender<Msg>) {
        // Without the check for an administrator: a runner is one.
        follow(job, launch, &tell);
    }

    fn publish_state(&self, _: &WidgetKind, state: State) {
        locked(&self.states).push(state);
    }

    fn publish_data(&self, _: &WidgetKind, _: Value) {}

    fn forget_data(&self, _: &WidgetKind) {}

    fn publish_live(&self, _: &WidgetKind, _: LiveView) {}
}

impl Bench {
    /// A machine that runs a widget whose program is `script`, beside `files` small files: the
    /// more there are, the longer its copy.
    fn new(script: &str, files: usize) -> Self {
        let base = tempfile::tempdir().unwrap();
        let from = base.path().join("jeu");
        fs::create_dir(&from).unwrap();
        let manifest = r#"{ "format": 4, "id": "jeu", "name": "Jeu", "description": "D.", "sizes": ["small"], "program": "a.ps1" }"#;
        for (name, text) in [
            ("widget.json", manifest),
            ("view.js", "1"),
            ("a.ps1", script),
        ] {
            fs::write(from.join(name), text).unwrap();
        }
        for n in 0..files {
            fs::write(from.join(format!("{n}.txt")), "x").unwrap();
        }
        let mut program = program(true, 1);
        program.access.program = Some("a.ps1".into());
        let (tell, told) = channel();
        let bench = Self {
            base: Arc::new(base),
            program: Arc::new(Mutex::new(program)),
            states: Arc::default(),
            tell: tell.clone(),
        };
        // The copies that are given back stay, for the test to look at.
        let machine = Machine::new(bench.clone(), tell, channel().0);
        thread::spawn(move || machine.run(&told));
        bench.say(Msg::Look);
        bench
    }

    fn say(&self, msg: Msg) {
        self.tell.send(msg).unwrap();
    }

    fn wait(&self, what: &str, mut seen: impl FnMut(&Self) -> bool) {
        let deadline = Instant::now() + PATIENCE;
        while !seen(self) {
            assert!(Instant::now() < deadline, "{what}: {:?}", self.states());
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn states(&self) -> Vec<State> {
        locked(&self.states).clone()
    }

    /// The copy under way, or the one that runs.
    fn is_copied(&self) -> bool {
        let copies = fs::read_dir(self.base.path().join("copies"));
        copies.is_ok_and(|mut copies| copies.next().is_some())
    }

    /// Whether the script got as far as making the file `ran`.
    fn ran(&self) -> bool {
        self.base.path().join("ran").exists()
    }
}

/// Makes the file `ran`, two folders above its copy, then never reads nor ends.
const DEAF: &str = "$null = New-Item (Join-Path $PSScriptRoot '..\\..\\ran'); Start-Sleep 600";

#[test]
fn an_agreement_withdrawn_while_it_starts_leaves_nothing_behind() {
    let bench = Bench::new(DEAF, 3_000);
    bench.wait("no copy", Bench::is_copied);
    locked(&bench.program).allowed = false;
    bench.say(Msg::Look);
    bench.wait("not idle", |b| b.states().last() == Some(&State::Idle));
    bench.wait("the copy stays", |b| !b.is_copied());
    // The machine heard that this start is over: the next one begins.
    locked(&bench.program).allowed = true;
    bench.say(Msg::Look);
    bench.wait("no second start", Bench::ran);
    assert_eq!(
        bench.states()[..4],
        [
            State::Starting,
            State::Idle,
            State::Starting,
            State::Running
        ]
    );
    bench.say(Msg::Quit(channel().0));
}

#[test]
fn a_hold_during_a_copy_is_answered_once_it_is_given_up() {
    let bench = Bench::new(DEAF, 3_000);
    bench.wait("no copy", Bench::is_copied);
    let (done, gone) = channel();
    bench.say(Msg::Hold(kind(), done));
    gone.recv_timeout(PATIENCE).expect("it is answered");
    assert!(!bench.is_copied(), "nothing of it is left");
    assert!(!bench.ran());
    // Held, it does not start, however often the machine looks.
    bench.say(Msg::Look);
    thread::sleep(Duration::from_millis(300));
    assert!(!bench.is_copied());
    bench.say(Msg::Release(kind()));
    bench.wait("it does not start again", Bench::ran);
    bench.say(Msg::Quit(channel().0));
}

#[test]
fn quitting_ends_a_program_that_is_deaf_after_a_second() {
    let bench = Bench::new(DEAF, 0);
    bench.wait("it does not run", Bench::ran);
    let (done, gone) = channel();
    let begun = Instant::now();
    bench.say(Msg::Quit(done));
    gone.recv_timeout(PATIENCE).expect("it is answered");
    let took = begun.elapsed();
    assert!(
        took >= Duration::from_secs(1),
        "it had time to end: {took:?}"
    );
    assert!(took < Duration::from_secs(10), "{took:?}");
    let log = fs::read_to_string(bench.base.path().join("jeu.log")).unwrap();
    assert!(
        log.lines().any(|line| line.contains("arrêté (code ")),
        "{log}"
    );
}
