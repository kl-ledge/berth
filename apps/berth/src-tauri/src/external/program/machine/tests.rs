use std::sync::mpsc::channel;
use std::time::Duration;

use berth_core::external::life::State;
use serde_json::json;

use super::*;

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
    }
}

fn one() -> One {
    // Nobody listens to what it says to the machine.
    One::new(&kind(), channel().0)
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
    let mut one = One::new(&kind(), tell);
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
