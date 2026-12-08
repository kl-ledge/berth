//! The actions of the active application's menu and where each goes: the two snaps are
//! placed by Berth (the same path as Ctrl Alt ← →), the others are requests to the window.
//!
//! It performs nothing: [`super::act`] carries the route out.

use berth_core::placement::PlaceKey;
use berth_shell::WindowAction;
use serde::Deserialize;

/// An action of the active application's menu, as the view sends it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppAction {
    /// Minimize the window.
    Minimize,
    /// Maximize it, or restore it when maximized.
    ToggleMaximize,
    /// Send F11.
    Fullscreen,
    /// Place it in the left half, through Berth.
    SnapLeft,
    /// Place it in the right half, through Berth.
    SnapRight,
    /// Close the window.
    Close,
    /// Close every window of the application.
    QuitApp,
    /// Send F1.
    Help,
}

/// Where a menu action goes: Berth's placement, or a request to the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Route {
    /// Placed through [`crate::placement::place`].
    Place(PlaceKey),
    /// Sent through [`berth_shell::act`].
    Act(WindowAction),
}

impl AppAction {
    /// Where this action goes.
    pub(super) fn route(self) -> Route {
        match self {
            AppAction::SnapLeft => Route::Place(PlaceKey::LeftHalf),
            AppAction::SnapRight => Route::Place(PlaceKey::RightHalf),
            AppAction::Minimize => Route::Act(WindowAction::Minimize),
            AppAction::ToggleMaximize => Route::Act(WindowAction::ToggleMaximize),
            AppAction::Fullscreen => Route::Act(WindowAction::Fullscreen),
            AppAction::Close => Route::Act(WindowAction::Close),
            AppAction::QuitApp => Route::Act(WindowAction::QuitApp),
            AppAction::Help => Route::Act(WindowAction::Help),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_snaps_through_berth_and_sends_the_rest_to_the_window() {
        assert_eq!(
            AppAction::SnapLeft.route(),
            Route::Place(PlaceKey::LeftHalf)
        );
        assert_eq!(
            AppAction::SnapRight.route(),
            Route::Place(PlaceKey::RightHalf)
        );
        for (action, request) in [
            (AppAction::Minimize, WindowAction::Minimize),
            (AppAction::ToggleMaximize, WindowAction::ToggleMaximize),
            (AppAction::Fullscreen, WindowAction::Fullscreen),
            (AppAction::Close, WindowAction::Close),
            (AppAction::QuitApp, WindowAction::QuitApp),
            (AppAction::Help, WindowAction::Help),
        ] {
            assert_eq!(action.route(), Route::Act(request), "{action:?}");
        }
    }
}
