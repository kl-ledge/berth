//! The panel area of a bar: the window grows downwards while one of its panels is open,
//! takes the keyboard, and gives the foreground back when it folds. The acrylic comes off
//! before the window grows and goes back on once it has folded ([`super::glass`]).
//!
//! The decisions are pure, in [`super::panel`]; this module applies them to the window.

use super::panel::{closing, give_back_at_opening, panel_may_open, Choice, Closing};
use super::{BarWindow, Panel, BARS};
use berth_shell::WindowHandle;

use crate::foreground::AppAction;
use crate::windows::place;

impl BarWindow {
    /// Shrinks the window back to the bar, puts its glass back once it is the strip
    /// alone, and makes clicks leave the foreground alone again; returns the panel that
    /// was open, if any.
    pub(super) fn fold(&mut self) -> Option<Panel> {
        let panel = self.panel.take()?;
        place(self.handle, self.window_rect());
        self.dress();
        berth_shell::set_no_activate(self.handle, true);
        Some(panel)
    }
}

/// Opens or closes the panel area of bar `label`. Main thread only. A hidden bar opens
/// no panel.
///
/// Opening grows the window to the placement's `open_rect`, reservation unchanged, lets
/// it take the foreground and gives it the foreground, for the keyboard of the menus.
/// Closing shrinks it back, makes clicks leave the foreground alone again, and hands the
/// foreground back to the window that had it at the opening (a Berth window, such as
/// Réglages, only while it is alive and shown); only while the bar still
/// holds it, so that a click elsewhere which closed the panel keeps its own window in front.
pub fn set_panel(label: &str, open: bool) {
    if !open {
        close_panel(label, Choice::Dismiss);
        return;
    }
    BARS.with_borrow_mut(|bars| {
        let Some(bar) = bars.windows.iter_mut().find(|bar| bar.label == label) else {
            return;
        };
        if !panel_may_open(bar.placement.visible, bar.panel.is_some()) {
            return;
        }
        let give_back = give_back_at_opening(berth_shell::foreground_window(), bar.handle);
        bar.panel = Some(Panel { give_back });
        // Off before the window grows, so that DWM never frosts the grown rectangle.
        bar.dress();
        berth_shell::set_no_activate(bar.handle, false);
        place(bar.handle, bar.window_rect());
        // The click that opened the panel went to this process, which may therefore
        // set the foreground (see `give_foreground`).
        berth_shell::give_foreground(bar.handle);
    });
}

/// Closes the panel area of bar `label` for `choice` (see [`closing`]): folds it, gives
/// the foreground where the choice wants it, and returns the action to run next, which
/// may block, off the main thread. Main thread only. A choice made while the panel was
/// already folded still gives its window the foreground and returns its action.
pub fn close_panel(label: &str, choice: Choice) -> Option<AppAction> {
    let folded = BARS.with_borrow_mut(|bars| {
        let bar = bars.windows.iter_mut().find(|bar| bar.label == label)?;
        let panel = bar.fold()?;
        let in_front = berth_shell::foreground_window() == Some(bar.handle);
        Some((in_front, panel.give_back))
    });
    let (in_front, at_opening) = folded.unwrap_or((false, None));
    let Closing { give_to, then } = closing(choice, in_front, at_opening);
    if let Some(window) = give_to {
        hand_foreground(window);
    }
    then
}

/// Gives the foreground to `window` as a closing panel does: a Berth window (Réglages)
/// only if it is still alive and shown, which `give_foreground` checks; another one is
/// activated, restored first when minimized.
pub fn hand_foreground(window: WindowHandle) {
    if berth_shell::is_own_window(window) {
        berth_shell::give_foreground(window);
    } else {
        berth_shell::activate(window);
    }
}
