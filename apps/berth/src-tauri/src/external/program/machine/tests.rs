use std::fs;
use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::Duration;

use berth_core::external::life::State;
use berth_core::external::live::Names;
use berth_core::external::secret::Secret;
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
            accounts: ["compte".to_owned()].into(),
            secrets: ["cle".to_owned(), "compte".to_owned()].into(),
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
    assert!(!one.say(wire::action(1, "a", &json!(null), Origin::Tile)));
}

#[test]
fn a_widget_without_a_program_has_a_log_too() {
    let (tell, told) = channel();
    let bench = Bench::idle(tempfile::tempdir().unwrap(), tell.clone());
    let machine = Machine::new(bench.clone(), tell, channel().0);
    let other = WidgetKind::parse("autre").unwrap();
    bench.say(Msg::Note(
        other,
        "barre : « title » n’est pas valide".into(),
    ));
    // Its folder says nothing of a program: the machine looks at it and leaves it alone.
    locked(&bench.program).allowed = false;
    thread::spawn(move || machine.run(&told));
    let log = bench.base.path().join("jeu.log");
    bench.wait("the note", |_| {
        fs::read_to_string(&log)
            .is_ok_and(|text| text.ends_with(" barre : « title » n’est pas valide\n"))
    });
    assert_eq!(bench.states(), []);
}

#[test]
fn new_files_never_get_the_data_of_the_former_program() {
    let (tell, _told) = channel();
    let bench = Bench::idle(tempfile::tempdir().unwrap(), tell.clone());
    let mut machine = Machine::new(bench.clone(), tell, channel().0);
    let kind = kind();
    let say = |machine: &Machine<Bench>, n: u32| {
        let mut lines = wire::LineReader::default();
        let line = format!("{{\"type\":\"data\",\"data\":{n}}}\n");
        for line in lines.push(line.as_bytes()) {
            machine.ones[&kind].talk.take(line);
        }
    };
    machine.look();
    say(&machine, 1);
    machine.tick();
    assert_eq!(*locked(&bench.data), Some(json!(1)));

    // It speaks until it is gone, and may have spoken just before.
    say(&machine, 2);
    locked(&bench.program).revision = 2;
    machine.look();
    assert_eq!(*locked(&bench.data), None);
    say(&machine, 3);
    machine.ones.get_mut(&kind).unwrap().pace = Pace::default();
    machine.tick();
    assert_eq!(*locked(&bench.data), None);

    // The former start is over: the next program is heard, not what was left of the former.
    say(&machine, 4);
    machine.happened(&kind, Event::Exited(1));
    machine.tick();
    assert_eq!(*locked(&bench.data), None);
    say(&machine, 5);
    machine.tick();
    assert_eq!(*locked(&bench.data), Some(json!(5)));

    // It waits to be tried again: new files start it at once.
    machine.happened(&kind, Event::Exited(2));
    locked(&bench.program).revision = 3;
    machine.look();
    assert_eq!(*locked(&bench.data), None);
    say(&machine, 6);
    machine.tick();
    assert_eq!(*locked(&bench.data), Some(json!(6)));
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
    /// What Windows would keep.
    kept: Arc<Mutex<BTreeMap<String, String>>>,
    /// The data that a view would read now.
    data: Arc<Mutex<Option<Value>>>,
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

    fn publish_data(&self, _: &WidgetKind, revision: u32, data: Value) {
        assert_eq!(revision, locked(&self.program).revision);
        *locked(&self.data) = Some(data);
    }

    fn forget_data(&self, _: &WidgetKind) {
        *locked(&self.data) = None;
    }

    fn secrets(&self, _: &WidgetKind, settings: &BTreeSet<String>) -> Option<Told> {
        assert!(settings.contains("cle"));
        let kept = locked(&self.kept).clone();
        if kept.contains_key("refuse") {
            return None;
        }
        let kept = kept.into_iter();
        Some(Told {
            secrets: kept
                .map(|(id, one)| (id, Secret::new(one).unwrap()))
                .collect(),
            numbers: BTreeMap::new(),
        })
    }

    fn renew(&self, _: &WidgetKind, one: Renewed) -> Option<Renewed> {
        let mut kept = locked(&self.kept);
        if kept.contains_key("refuse-write") {
            return Some(one);
        }
        match one.secret {
            Some(secret) => kept.insert(one.setting, secret.expose().into()),
            None => kept.remove(&one.setting),
        };
        None
    }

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
        let (tell, told) = channel();
        let bench = Self::idle(base, tell.clone());
        // The copies that are given back stay, for the test to look at.
        let machine = Machine::new(bench.clone(), tell, channel().0);
        thread::spawn(move || machine.run(&told));
        bench.say(Msg::Look);
        bench
    }

    /// What a machine would run, without one.
    fn idle(base: tempfile::TempDir, tell: Sender<Msg>) -> Self {
        let mut program = program(true, 1);
        program.access.program = Some("a.ps1".into());
        Self {
            base: Arc::new(base),
            program: Arc::new(Mutex::new(program)),
            states: Arc::default(),
            data: Arc::default(),
            kept: Arc::new(Mutex::new([("cle".into(), "cle-s3cret".into())].into())),
            tell,
        }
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

/// One JSON object per line, without waiting for more than a line.
fn heard(one: &One, line: &Value) {
    for line in wire::LineReader::default().push(format!("{line}\n").as_bytes()) {
        one.talk.take(line);
    }
}

#[test]
fn the_secrets_a_program_gives_are_kept_once_a_second_and_the_last_as_it_ends() {
    let mut one = one();
    one.follow(program(true, 1), true);
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let give = |one: &One, setting: &str, value: Value| {
        heard(
            one,
            &json!({ "type": "secret", "setting": setting, "value": value }),
        );
    };
    give(&one, "compte", json!("nobody signed in"));
    assert!(one.renewed(start, true).is_empty());
    locked(&one.talk.accounts).told([("compte".to_owned(), 3)].into());
    give(&one, "compte", json!("one"));
    // A key is the person's, and the other is not in `widget.json`.
    give(&one, "cle", json!("no"));
    give(&one, "autre", json!("no"));
    let first = texts(one.renewed(start, false));
    assert_eq!(first, [("compte".to_owned(), 3, Some("one".to_owned()))]);
    give(&one, "compte", json!("two"));
    assert!(one.renewed(at(10), false).is_empty());
    assert_eq!(one.deadline(at(10)), Some(at(1000)));
    let last = texts(one.renewed(at(10), true));
    assert_eq!(last, [("compte".to_owned(), 3, Some("two".to_owned()))]);
    give(&one, "compte", json!(null));
    assert_eq!(
        texts(one.renewed(at(2000), false)),
        [("compte".to_owned(), 3, None)]
    );
    give(&one, "compte", json!("late"));
    one.allowed = false;
    assert!(one.renewed(at(9000), false).is_empty());
    // Held for an update, its last secret still counts: the vault asks for the agreement.
    let last = texts(one.renewed(at(9000), true));
    assert_eq!(last, [("compte".to_owned(), 3, Some("late".to_owned()))]);
}

#[test]
fn the_answer_to_a_sign_in_takes_the_place_of_what_came_before() {
    let mut one = one();
    one.follow(program(true, 1), true);
    let start = Instant::now();
    locked(&one.talk.accounts).told([("compte".to_owned(), 3)].into());
    let sign_in = |one: &One, number: u64| {
        let (asker, answer) = tokio::sync::oneshot::channel();
        let id = locked(&one.talk.calls).open(asker, start).unwrap();
        let typed = serde_json::from_value(json!({ "password": "bon-passe" })).unwrap();
        let until = start + Duration::from_secs(120);
        one.talk.signs_in(id, "compte", number, &typed, until);
        (id, answer)
    };
    let secret = |value: Value| json!({ "type": "secret", "setting": "compte", "value": value });
    let reply = |id: u64, result: Value| json!({ "type": "reply", "id": id, "result": result });
    let good = json!({ "secret": "jeton-s3cret", "label": "moi" });

    // It gives up the former secret, then answers, all at once.
    let (id, mut answer) = sign_in(&one, 4);
    let lines = [secret(json!(null)), reply(id, good.clone())];
    lines.iter().for_each(|line| heard(&one, line));
    assert_eq!(answer.try_recv().unwrap(), Ok(good.clone()));
    assert!(one.renewed(start, true).is_empty());
    let masked = locked(&one.talk.hidden).mask("reçu jeton-s3cret");
    assert_eq!(masked, "reçu •••", "before anyone kept it");
    heard(&one, &secret(json!("plus neuf")));
    let after = texts(one.renewed(start, true));
    assert_eq!(
        after,
        [("compte".to_owned(), 4, Some("plus neuf".to_owned()))]
    );

    // An answer that is none, or comes too late, changes nothing but the log.
    let (id, _answer) = sign_in(&one, 5);
    heard(&one, &secret(json!("encore")));
    heard(&one, &reply(id, json!({ "secret": "sans-nom" })));
    let (id, _answer) = sign_in(&one, 6);
    locked(&one.talk.calls).close(id);
    let late = json!({ "secret": "trop-tard", "label": "moi" });
    heard(&one, &reply(id, late));
    let kept = texts(one.renewed(start, true));
    assert_eq!(kept, [("compte".to_owned(), 4, Some("encore".to_owned()))]);
    let masked = locked(&one.talk.hidden).mask("sans-nom, trop-tard");
    assert_eq!(masked, "•••, •••");
}

#[test]
fn a_refusal_of_windows_is_asked_again_later() {
    let (mut one, now) = (one(), Instant::now());
    one.follow(program(true, 1), true);
    one.stale = true;
    assert!(one.is_to_be_told(now));
    one.retry = Some(now + RETRY);
    assert!(!one.is_to_be_told(now));
    assert_eq!(one.deadline(now), Some(now + RETRY));
    assert!(one.is_to_be_told(now + RETRY));
    one.stale = false;
    assert_eq!(one.deadline(now), None);
}

#[test]
fn a_secret_that_windows_refuses_is_given_again_unless_a_newer_came() {
    let mut one = one();
    one.follow(program(true, 1), true);
    let start = Instant::now();
    locked(&one.talk.accounts).told([("compte".to_owned(), 3)].into());
    let give = |one: &One, value: &str| {
        heard(
            one,
            &json!({ "type": "secret", "setting": "compte", "value": value }),
        );
    };
    let expect = |text: &str| vec![("compte".to_owned(), 3, Some(text.to_owned()))];
    give(&one, "one");
    let refused = one.renewed(start, false).remove(0);
    one.put_back(refused, start);
    assert!(one
        .renewed(start + 2 * Duration::from_secs(1), false)
        .is_empty());
    assert_eq!(one.deadline(start), Some(start + RETRY));
    let refused = one.renewed(start + RETRY, false).remove(0);
    assert_eq!(refused.secret.as_ref().unwrap().expose(), "one");
    give(&one, "two");
    one.put_back(refused, start + RETRY);
    // Before the next program is told its secrets, for instance.
    assert_eq!(texts(one.renewed(start + RETRY, true)), expect("two"));
    assert_eq!(one.deadline(start + RETRY), None);
}

#[test]
fn a_former_secret_is_not_told_while_windows_refuses_the_new_one() {
    let bench = Bench::idle(tempfile::tempdir().unwrap(), channel().0);
    let mut one = one();
    one.follow(program(true, 1), true);
    one.secrets = ["cle".to_owned()].into();
    locked(&one.talk.accounts).told([("compte".to_owned(), 3)].into());
    let keep =
        |setting: &str, value: &str| locked(&bench.kept).insert(setting.into(), value.into());
    keep("compte", "former");
    keep("refuse-write", "x");
    heard(
        &one,
        &json!({ "type": "secret", "setting": "compte", "value": "newer" }),
    );
    let start = Instant::now();
    assert!(one.tell_secrets(&bench, &kind()).is_none());
    assert!(one.stale && one.retry.is_some_and(|at| at >= start + RETRY));
    locked(&bench.kept).remove("refuse-write");
    let told = one.tell_secrets(&bench, &kind()).unwrap();
    assert_eq!(told["compte"].expose(), "newer");
}

/// Writes all it is told in its log.
const TELLS: &str = r#"
$reader = New-Object IO.StreamReader ([Console]::OpenStandardInput()), (New-Object Text.UTF8Encoding $false)
while ($null -ne ($line = $reader.ReadLine())) { [Console]::Error.WriteLine("lu $line") }
"#;

#[test]
fn a_program_is_told_nothing_false_while_windows_refuses_its_secrets() {
    let bench = Bench::new(TELLS, 0);
    let log = || fs::read_to_string(bench.base.path().join("jeu.log")).unwrap_or_default();
    bench.wait("not started", |_| log().contains("\"type\":\"start\""));
    let kept = std::mem::take(&mut *locked(&bench.kept));
    locked(&bench.kept).insert("refuse".into(), String::new());
    bench.say(Msg::Secrets(kind()));
    bench.say(Msg::SignOut(kind(), "compte".into()));
    bench.say(Msg::Look);
    bench.say(Msg::SignOut(kind(), "compte".into()));
    let twice = |log: String| log.matches("\"type\":\"signOut\"").count() == 2;
    bench.wait("not told", |_| twice(log()));
    assert!(!log().contains("\"type\":\"settings\""), "{}", log());
    *locked(&bench.kept) = kept;
    bench.say(Msg::Secrets(kind()));
    bench.wait("not told", |_| log().contains("\"type\":\"settings\""));
    bench.say(Msg::Quit(channel().0));
}

/// What [`One::renewed`] gave, to compare.
fn texts(renewed: Vec<Renewed>) -> Vec<(String, u64, Option<String>)> {
    let text = |secret: Option<Secret>| secret.map(|secret| secret.expose().to_owned());
    let one = |one: Renewed| (one.setting, one.number, text(one.secret));
    renewed.into_iter().map(one).collect()
}

/// Signs in as asked, tells its error output all it was given, and answers.
const SIGNS_IN: &str = r#"
$reader = New-Object IO.StreamReader ([Console]::OpenStandardInput()), (New-Object Text.UTF8Encoding $false)
function Say($message) { [Console]::Out.WriteLine((ConvertTo-Json $message -Compress)) }
while ($null -ne ($line = $reader.ReadLine())) {
  [Console]::Error.WriteLine("lu $line")
  $message = $line | ConvertFrom-Json
  if ($message.type -ne 'signIn') { continue }
  if ($message.fields.password -eq 'bon-passe') {
    Say @{ type = 'reply'; id = $message.id; result = @{ secret = 'jeton-s3cret'; label = 'moi' } }
  } else {
    Say @{ type = 'reply'; id = $message.id; error = "refus de $($message.fields.password)" }
  }
}
"#;

#[test]
fn a_sign_in_is_answered_and_its_log_shows_no_secret() {
    let bench = Bench::new(SIGNS_IN, 0);
    bench.wait("it does not run", |b| b.states().contains(&State::Running));
    let sign_in = |password: &str| {
        let typed = json!({ "password": password });
        let (asker, answer) = tokio::sync::oneshot::channel();
        bench.say(Msg::SignIn {
            kind: kind(),
            setting: "compte".into(),
            number: 1,
            typed: serde_json::from_value(typed).unwrap(),
            asker,
        });
        answer.blocking_recv().unwrap()
    };
    assert_eq!(sign_in("faux-passe"), Err("refus de •••".into()));
    let good = sign_in("bon-passe").unwrap();
    assert_eq!(good, json!({ "secret": "jeton-s3cret", "label": "moi" }));
    // As the app does once it is kept.
    locked(&bench.kept).insert("compte".into(), "jeton-s3cret".into());
    bench.say(Msg::Secrets(kind()));
    bench.say(Msg::SignOut(kind(), "compte".into()));
    let log = || fs::read_to_string(bench.base.path().join("jeu.log")).unwrap_or_default();
    let told = ["\"type\":\"settings\"", "\"type\":\"signOut\""];
    bench.wait("not told", |_| told.iter().all(|line| log().contains(line)));
    let log = log();
    for told in ["\"type\":\"start\"", "\"type\":\"signIn\"", "•••"] {
        assert!(log.contains(told), "{told}: {log}");
    }
    for secret in ["cle-s3cret", "faux-passe", "bon-passe", "jeton-s3cret"] {
        assert!(!log.contains(secret), "{log}");
    }
    bench.say(Msg::Quit(channel().0));
}
