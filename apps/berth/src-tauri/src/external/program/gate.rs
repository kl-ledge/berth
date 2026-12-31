//! Whether a program that is about to start still may.

use std::sync::Mutex;

use super::locked;

/// Open until the start it guards is given up: the agreement was withdrawn, the widget leaves,
/// or Berth quits. It never opens again; the next start has its own.
#[derive(Debug, Default)]
pub struct Gate {
    withdrawn: Mutex<bool>,
}

impl Gate {
    /// Gives the start up. Once this returns, either the program was started before, or it
    /// never will be: this waits for a start under way, which is a call to Windows.
    pub fn withdraw(&self) {
        *locked(&self.withdrawn) = true;
    }

    /// Whether it was given up.
    pub fn is_withdrawn(&self) -> bool {
        *locked(&self.withdrawn)
    }

    /// Runs `start` unless it was given up, and holds off [`Gate::withdraw`] meanwhile.
    pub fn pass<T>(&self, start: impl FnOnce() -> T) -> Option<T> {
        let withdrawn = locked(&self.withdrawn);
        (!*withdrawn).then(start)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::Duration;

    use super::*;

    #[test]
    fn nothing_starts_once_it_is_withdrawn() {
        let gate = Gate::default();
        assert_eq!(gate.pass(|| 1), Some(1));
        assert!(!gate.is_withdrawn());
        gate.withdraw();
        assert!(gate.is_withdrawn());
        assert_eq!(gate.pass(|| 1), None);
    }

    #[test]
    fn withdrawing_waits_for_a_start_under_way() {
        let (gate, started) = (Gate::default(), AtomicBool::new(false));
        thread::scope(|scope| {
            let (inside, entered) = std::sync::mpsc::channel();
            let (gate, started) = (&gate, &started);
            scope.spawn(move || {
                gate.pass(|| {
                    inside.send(()).unwrap();
                    thread::sleep(Duration::from_millis(100));
                    started.store(true, Ordering::SeqCst);
                })
            });
            entered.recv().unwrap();
            gate.withdraw();
            assert!(
                started.load(Ordering::SeqCst),
                "it is known to have started"
            );
        });
    }
}
