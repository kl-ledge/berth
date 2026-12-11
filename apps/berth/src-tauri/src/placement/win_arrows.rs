//! Win+arrows: which key events the keyboard hook swallows, and which way they send the
//! window.
//!
//! It is pure: [`WinArrows::verdict`] reads one key event and answers, keeping each
//! arrow's state and whether Win's release needs the neutral key. It installs no hook and
//! places nothing: [`super::win_hook`] does both.
//!
//! A low-level hook cannot tell a first press from an auto-repeat (`KBDLLHOOKSTRUCT` has
//! no previous-state bit), so each arrow's state is followed through every event, passed
//! or not: only a press of an arrow that was up may place, and a release is swallowed
//! only when its press was, or the application would keep the key down.
//! Source: <https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-kbdllhookstruct>
//!
//! Win+↑ and Win+↓ are here too since the owner asked the four arrows to change screen
//! (`berth_core::placement::step`): Windows would maximize and minimize instead.
//!
//! Injected events pass, so that no program can place a window through the hook, and so
//! that Berth's own neutral key is never read. A debug build started with
//! [`BENCH_ENV`] at `1` reads them as physical instead ([`bench_mode`]), so that the
//! Windows bench can play the Win+arrows with `SendInput`. A release build never does.

use std::ffi::OsStr;

use berth_core::placement::Direction;
use berth_shell::KeyEvent;

// Virtual-key codes.
// Source: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_LWIN: u16 = 0x5B;
const VK_RWIN: u16 = 0x5C;

/// The variable that turns the bench mode on in a debug build.
#[cfg_attr(not(debug_assertions), allow(dead_code))]
pub const BENCH_ENV: &str = "BERTH_BENCH_INJECTED_AS_PHYSICAL";

/// Whether injected key events are read as physical: only in a debug build (`debug`, from
/// `cfg!(debug_assertions)`) whose [`BENCH_ENV`] is exactly `1`. A release build does not
/// call it ([`super::win_hook`]).
#[cfg_attr(not(debug_assertions), allow(dead_code))]
pub fn bench_mode(debug: bool, variable: Option<&OsStr>) -> bool {
    debug && variable == Some(OsStr::new("1"))
}

/// What the hook does with one key event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Let it through.
    Pass,
    /// Keep it from every other application.
    Swallow,
    /// Keep it, and send the window in front this way.
    SwallowAndStep(Direction),
    /// Win's release after a swallowed Win+arrow: send the neutral key first, then let it
    /// through, or Windows reads a lone Win press and opens Start.
    PassAfterNeutralKey,
}

/// Where one arrow key is, as the hook saw it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Arrow {
    /// Released, or never seen.
    #[default]
    Up,
    /// Down, and its press went to the application: so do its repeats and its release.
    Passed,
    /// Down, and its press was swallowed: so are its repeats and its release.
    Swallowed,
}

/// The state of the keys the hook follows: each arrow, and whether one was swallowed
/// since Win went down.
#[derive(Debug, Default)]
pub struct WinArrows {
    left: Arrow,
    right: Arrow,
    up: Arrow,
    down: Arrow,
    masked: bool,
    injected_as_physical: bool,
}

impl WinArrows {
    /// A fresh state. `injected_as_physical` is the bench mode ([`bench_mode`]); without
    /// it every injected event passes.
    pub fn new(injected_as_physical: bool) -> WinArrows {
        WinArrows {
            injected_as_physical,
            ..WinArrows::default()
        }
    }

    /// The verdict on `event`. `placeable` says whether Berth may place the window in
    /// front; it is asked only for a Win+arrow press, the one case that needs it.
    ///
    /// - A Win+arrow pressed while that arrow was up, with neither Shift, Ctrl nor
    ///   Alt, on a window Berth may place: swallowed and placed. Its repeats and its
    ///   release are swallowed and place nothing more.
    /// - An arrow whose press passed: its repeats and its release pass, Win or not.
    /// - Win released after a swallow: [`Verdict::PassAfterNeutralKey`], once. A fresh Win
    ///   press forgets a swallow whose Win release was never seen.
    /// - Anything else, and every injected event (Berth's own neutral key among them):
    ///   passed. In the bench mode, injected events are read as physical ones; the neutral
    ///   key, neither an arrow nor Win, still passes.
    pub fn verdict(&mut self, event: KeyEvent, placeable: impl FnOnce() -> bool) -> Verdict {
        if event.injected && !self.injected_as_physical {
            return Verdict::Pass;
        }
        let (arrow, direction) = match event.key {
            VK_LEFT => (&mut self.left, Direction::Left),
            VK_RIGHT => (&mut self.right, Direction::Right),
            VK_UP => (&mut self.up, Direction::Up),
            VK_DOWN => (&mut self.down, Direction::Down),
            VK_LWIN | VK_RWIN => return self.win(event),
            _ => return Verdict::Pass,
        };
        if event.up {
            return match std::mem::take(arrow) {
                Arrow::Swallowed => Verdict::Swallow,
                Arrow::Up | Arrow::Passed => Verdict::Pass,
            };
        }
        match *arrow {
            Arrow::Swallowed => return Verdict::Swallow,
            Arrow::Passed => return Verdict::Pass,
            Arrow::Up => {}
        }
        let m = event.modifiers;
        if !m.win || m.shift || m.ctrl || m.alt || !placeable() {
            *arrow = Arrow::Passed;
            return Verdict::Pass;
        }
        *arrow = Arrow::Swallowed;
        self.masked = true;
        Verdict::SwallowAndStep(direction)
    }

    /// The verdict on a Win key event: always passed, after the neutral key when it
    /// releases a swallowed combination. A Win press with no Win already held (its own
    /// state lags in the hook, so a repeat shows Win held) forgets an older swallow.
    fn win(&mut self, event: KeyEvent) -> Verdict {
        if !event.up {
            if !event.modifiers.win {
                self.masked = false;
            }
            return Verdict::Pass;
        }
        if std::mem::take(&mut self.masked) {
            Verdict::PassAfterNeutralKey
        } else {
            Verdict::Pass
        }
    }
}

#[cfg(test)]
mod tests;
