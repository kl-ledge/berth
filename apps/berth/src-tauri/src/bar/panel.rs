//! The pure decisions about a bar's panel and the search: when the search window changes
//! its glass, which window gets the foreground when the panel closes and
//! what runs after that. Touches no window.

use berth_core::settings::Surface;
use berth_shell::WindowHandle;

use crate::foreground::AppAction;

/// What to ask of DWM for the search window, which wears the acrylic or not (`worn`):
/// `Some(on)` when `surface` wants otherwise, `None` when it already wears what it should.
pub fn glass_change(worn: bool, surface: Surface) -> Option<bool> {
    let wanted = surface.is_glass();
    (wanted != worn).then_some(wanted)
}

/// The window to hand the foreground back to when the panel closes: the one in front
/// at the opening, unless it is the bar itself.
pub fn give_back_at_opening(
    in_front: Option<WindowHandle>,
    bar: WindowHandle,
) -> Option<WindowHandle> {
    in_front.filter(|window| *window != bar)
}

/// Why a panel closes: dismissed, or a menu choice that Rust carries out after the close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Closed without a choice (Escape, a press outside, a choice handled elsewhere).
    Dismiss,
    /// A Windows Settings page is opening: the page must come forward, so the previous
    /// window does not get the foreground.
    Page,
    /// An action of the application menu, on its target: the active application's window,
    /// when one is known.
    Act(AppAction, Option<WindowHandle>),
    /// A window of the « Fenêtre » menu, to bring forward.
    Activate(WindowHandle),
}

/// What closing a panel does, in this order: give the foreground to `give_to`, then run
/// `then` on the window in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closing {
    /// The window that gets the foreground; `None` leaves it where it is.
    pub give_to: Option<WindowHandle>,
    /// The action to run once the foreground is given.
    pub then: Option<AppAction>,
}

/// What to do when the panel closes for `choice`, while the bar holds the foreground
/// (`bar_in_front`) or not, `at_opening` being [`give_back_at_opening`].
pub fn closing(choice: Choice, bar_in_front: bool, at_opening: Option<WindowHandle>) -> Closing {
    let back = at_opening.filter(|_| bar_in_front);
    match choice {
        Choice::Dismiss => Closing {
            give_to: back,
            then: None,
        },
        Choice::Page => Closing {
            give_to: None,
            then: None,
        },
        Choice::Act(action, target) => Closing {
            give_to: target.or(at_opening).filter(|_| bar_in_front),
            then: Some(action),
        },
        Choice::Activate(window) => Closing {
            give_to: Some(window),
            then: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: WindowHandle = WindowHandle(7);
    const OTHER: WindowHandle = WindowHandle(9);

    #[test]
    fn an_action_runs_after_the_foreground_went_back_to_its_window() {
        // Run first, « Réduire » was undone by the hand-back, which restores a minimized window.
        assert_eq!(
            closing(Choice::Act(AppAction::Minimize, Some(APP)), true, Some(APP)),
            Closing {
                give_to: Some(APP),
                then: Some(AppAction::Minimize)
            }
        );
    }

    #[test]
    fn an_action_gives_the_foreground_to_its_target_not_to_reglages() {
        // Réglages in front at the opening would take the keys meant for the application.
        let settings = WindowHandle(3);
        assert_eq!(
            closing(
                Choice::Act(AppAction::Fullscreen, Some(APP)),
                true,
                Some(settings)
            ),
            Closing {
                give_to: Some(APP),
                then: Some(AppAction::Fullscreen)
            }
        );
        assert_eq!(
            closing(Choice::Act(AppAction::Help, None), true, Some(settings)).give_to,
            Some(settings)
        );
    }

    #[test]
    fn a_chosen_window_gets_the_foreground_instead_of_the_one_at_opening() {
        assert_eq!(
            closing(Choice::Activate(OTHER), true, Some(APP)),
            Closing {
                give_to: Some(OTHER),
                then: None
            }
        );
    }

    #[test]
    fn a_settings_page_does_not_hand_the_foreground_back() {
        assert_eq!(
            closing(Choice::Page, true, Some(APP)),
            Closing {
                give_to: None,
                then: None
            }
        );
    }

    #[test]
    fn a_dismissal_gives_the_foreground_back_while_the_bar_holds_it() {
        let back = Closing {
            give_to: Some(APP),
            then: None,
        };
        assert_eq!(closing(Choice::Dismiss, true, Some(APP)), back);
        assert_eq!(
            closing(Choice::Dismiss, false, Some(APP)),
            Closing {
                give_to: None,
                then: None
            }
        );
    }

    #[test]
    fn a_choice_still_acts_when_the_bar_lost_the_foreground() {
        assert_eq!(
            closing(Choice::Act(AppAction::Close, Some(APP)), false, Some(APP)),
            Closing {
                give_to: None,
                then: Some(AppAction::Close)
            }
        );
        assert_eq!(
            closing(Choice::Activate(OTHER), false, None).give_to,
            Some(OTHER)
        );
    }

    #[test]
    fn the_glass_changes_only_when_the_surface_wants_otherwise() {
        assert_eq!(glass_change(false, Surface::Opaque), None);
        assert_eq!(glass_change(false, Surface::Translucent), Some(true));
        assert_eq!(glass_change(true, Surface::Translucent), None);
        assert_eq!(glass_change(true, Surface::Opaque), Some(false));
    }

    #[test]
    fn any_window_in_front_but_the_bar_gets_the_foreground_back() {
        let bar = WindowHandle(1);
        let settings = WindowHandle(2);
        assert_eq!(give_back_at_opening(Some(settings), bar), Some(settings));
        assert_eq!(give_back_at_opening(Some(bar), bar), None);
        assert_eq!(give_back_at_opening(None, bar), None);
    }
}
