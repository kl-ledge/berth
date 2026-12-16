//! The pure decisions about a bar and its panel: what the bar wears behind its strip and
//! what to ask of DWM for it, which window gets the foreground when the panel closes and
//! what runs after that. Touches no window.

use berth_core::settings::Surface;
use berth_shell::WindowHandle;

use crate::foreground::AppAction;
use crate::surface::{dress_of, Dress};

/// Whether a bar window wears Windows' acrylic: under a glass surface. An open panel no
/// longer changes it: the panels are drawn in a window of their own ([`crate::panel`]),
/// so the bar window stays the strip alone, whose rectangle DWM may frost.
pub fn wears_glass(surface: Surface) -> bool {
    surface.is_glass()
}

/// What to ask of DWM for a bar that wears the acrylic or not (`worn`): `Some(on)` when
/// [`wears_glass`] wants otherwise, `None` when it already wears what it should.
pub fn glass_change(worn: bool, surface: Surface) -> Option<bool> {
    let wanted = wears_glass(surface);
    (wanted != worn).then_some(wanted)
}

/// What a bar window wears behind its strip: the surface's dress ([`dress_of`]). Once
/// Windows refused the bar the accent (`accent_refused`), the acrylic stands in for it.
pub fn dress_wanted(surface: Surface, accent_refused: bool) -> Option<Dress> {
    match dress_of(surface) {
        Some(Dress::Accent) if accent_refused => Some(Dress::Acrylic),
        dress => dress,
    }
}

/// What to ask of Windows for a bar that wears `worn`: `Some(dress)` when
/// [`dress_wanted`] wants another one (`Some(None)` takes it off), `None` when it already
/// wears what it should. A bar whose accent was refused stays on the acrylic: asking
/// again at every sync would take its glass off and put it back each time.
pub fn dress_change(
    worn: Option<Dress>,
    surface: Surface,
    accent_refused: bool,
) -> Option<Option<Dress>> {
    let wanted = dress_wanted(surface, accent_refused);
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
    fn a_bar_wears_glass_under_a_glass_surface() {
        assert!(!wears_glass(Surface::Opaque));
        assert!(wears_glass(Surface::Translucent));
        assert!(wears_glass(Surface::Liquid));
    }

    #[test]
    fn a_bar_keeps_its_glass_while_a_panel_is_open() {
        // The panels are drawn in a window of their own: nothing in a bar's dress depends
        // on them, so a dressed bar is asked for no change, whatever opens under it.
        for surface in [Surface::Opaque, Surface::Translucent, Surface::Liquid] {
            let worn = dress_wanted(surface, false);
            assert_eq!(dress_change(worn, surface, false), None, "{surface:?}");
            assert_eq!(glass_change(worn.is_some(), surface), None, "{surface:?}");
        }
    }

    /// Runs `dress_change` over a sequence of surfaces and returns what was asked of
    /// Windows at each step, starting bare.
    fn changes(steps: &[Surface]) -> Vec<Option<Option<Dress>>> {
        let mut worn = None;
        steps
            .iter()
            .map(|&surface| {
                let change = dress_change(worn, surface, false);
                if let Some(dress) = change {
                    worn = dress;
                }
                change
            })
            .collect()
    }

    #[test]
    fn a_translucent_bar_wears_the_accent_and_a_liquid_one_the_acrylic() {
        assert_eq!(
            dress_wanted(Surface::Translucent, false),
            Some(Dress::Accent)
        );
        assert_eq!(dress_wanted(Surface::Liquid, false), Some(Dress::Acrylic));
        assert_eq!(dress_wanted(Surface::Opaque, false), None);
    }

    #[test]
    fn a_live_switch_changes_the_dress_once_per_step() {
        use Dress::{Accent, Acrylic};
        use Surface::{Liquid, Opaque, Translucent};
        let steps = [Opaque, Liquid, Liquid, Translucent, Translucent, Opaque];
        assert_eq!(
            changes(&steps),
            [
                None,
                Some(Some(Acrylic)),
                None,
                Some(Some(Accent)),
                None,
                Some(None)
            ]
        );
    }

    #[test]
    fn a_bar_whose_accent_was_refused_stays_on_the_acrylic() {
        // Asking again at every sync would take the glass off and put it back each
        // time: the blink this dress exists to remove.
        assert_eq!(
            dress_change(Some(Dress::Acrylic), Surface::Translucent, true),
            None
        );
        assert_eq!(
            dress_wanted(Surface::Translucent, true),
            Some(Dress::Acrylic)
        );
        assert_eq!(dress_wanted(Surface::Liquid, true), Some(Dress::Acrylic));
        assert_eq!(dress_wanted(Surface::Opaque, true), None);
    }

    #[test]
    fn a_bar_asks_for_the_accent_while_it_was_not_refused() {
        assert_eq!(
            dress_change(None, Surface::Translucent, false),
            Some(Some(Dress::Accent))
        );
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
