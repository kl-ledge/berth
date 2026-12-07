//! The pure decisions about a bar's panel: whether it may open, which window gets the
//! foreground when it closes and what runs after that, and whether the bar wears glass
//! meanwhile and what to ask of DWM for it. Touches no window.

use berth_core::settings::Surface;
use berth_shell::WindowHandle;

use crate::foreground::AppAction;

/// Whether a bar window wears Windows' acrylic: under a glass surface, while no panel is
/// open. An open panel grows the window downwards, and DWM would frost the whole grown
/// rectangle, not only the strip and the panel (ADR 0004: the backdrop covers the window
/// rectangle; a blur region does not clip it). The strip and the panel then keep their
/// tint over the desktop.
pub fn wears_glass(surface: Surface, panel_open: bool) -> bool {
    surface.is_glass() && !panel_open
}

/// What to ask of DWM for a bar that wears the acrylic or not (`worn`): `Some(on)` when
/// [`wears_glass`] wants otherwise, `None` when it already wears what it should.
pub fn glass_change(worn: bool, surface: Surface, panel_open: bool) -> Option<bool> {
    let wanted = wears_glass(surface, panel_open);
    (wanted != worn).then_some(wanted)
}

/// Whether a panel may open on a bar: only on a shown bar without one.
pub fn panel_may_open(bar_visible: bool, panel_open: bool) -> bool {
    bar_visible && !panel_open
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
    /// Closed without a choice (Escape, a click on the backdrop, a choice handled elsewhere).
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
    fn a_bar_wears_glass_under_a_glass_surface_while_no_panel_is_open() {
        assert!(!wears_glass(Surface::Opaque, false));
        assert!(wears_glass(Surface::Translucent, false));
        assert!(wears_glass(Surface::Liquid, false));
    }

    #[test]
    fn an_open_panel_takes_the_glass_off_its_bar() {
        assert!(!wears_glass(Surface::Translucent, true));
        assert!(!wears_glass(Surface::Liquid, true));
        assert!(!wears_glass(Surface::Opaque, true));
    }

    /// Runs `glass_change` over a sequence of (surface, panel open) and returns what
    /// was asked of DWM at each step, starting bare.
    fn changes(steps: &[(Surface, bool)]) -> Vec<Option<bool>> {
        let mut worn = false;
        steps
            .iter()
            .map(|&(surface, panel)| {
                let change = glass_change(worn, surface, panel);
                if let Some(on) = change {
                    worn = on;
                }
                change
            })
            .collect()
    }

    #[test]
    fn a_live_switch_puts_the_glass_on_and_off_once_each() {
        use Surface::{Liquid, Opaque, Translucent};
        let steps = [
            (Opaque, false),
            (Liquid, false),
            (Liquid, false),
            (Translucent, false),
            (Opaque, false),
        ];
        assert_eq!(changes(&steps), [None, Some(true), None, None, Some(false)]);
    }

    #[test]
    fn a_switch_while_a_panel_is_open_waits_for_the_close() {
        use Surface::{Liquid, Opaque};
        let steps = [
            (Liquid, false),
            (Liquid, true),
            (Opaque, true),
            (Liquid, true),
            (Liquid, false),
        ];
        assert_eq!(
            changes(&steps),
            [Some(true), Some(false), None, None, Some(true)]
        );
    }

    #[test]
    fn a_panel_under_opaque_changes_nothing() {
        let steps = [(Surface::Opaque, true), (Surface::Opaque, false)];
        assert_eq!(changes(&steps), [None, None]);
    }

    #[test]
    fn a_panel_opens_only_on_a_shown_bar_without_one() {
        assert!(panel_may_open(true, false));
        assert!(!panel_may_open(false, false));
        assert!(!panel_may_open(true, true));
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
