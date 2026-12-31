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

#[test]
fn a_look_tells_only_what_changed() {
    let mut one = One::new(&kind());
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
    let mut one = One::new(&kind());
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
    let mut one = One::new(&kind());
    one.holds = 1;
    assert_eq!(one.follow(program(true, 1), true), [Event::Wanted]);
    one.holds = 0;
    assert_eq!(one.follow(program(true, 1), true), [Event::Allowed]);
}

#[test]
fn nothing_is_said_to_a_program_that_does_not_run() {
    let one = One::new(&kind());
    assert!(!one.say(wire::action(1, "a", &json!(null))));
}

#[test]
fn it_sleeps_until_it_is_told_something_when_no_program_is_installed() {
    let (tell, told) = std::sync::mpsc::channel();
    assert!(matches!(next(&told, false), Err(RecvTimeoutError::Timeout)));
    let late = std::thread::spawn(move || {
        std::thread::sleep(3 * PERIOD);
        tell.send(Msg::Look).unwrap();
    });
    let begun = Instant::now();
    assert!(matches!(next(&told, true), Ok(Msg::Look)));
    assert!(begun.elapsed() >= 2 * PERIOD, "it woke up by itself");
    late.join().unwrap();
    assert!(matches!(
        next(&told, true),
        Err(RecvTimeoutError::Disconnected)
    ));
}
