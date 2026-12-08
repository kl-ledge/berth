//! Who had the foreground before a tile took it, and what to do when one of Berth's own
//! windows comes to the foreground.
//!
//! Pure bookkeeping, tested without windows; `front` feeds it the events and applies its
//! answers.

use berth_shell::WindowHandle;

/// One of Berth's windows that came to the foreground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnWindow {
    /// A desktop tile.
    Tile(WindowHandle),
    /// The settings window.
    Settings(WindowHandle),
    /// Any other Berth window (the tile menu).
    Other,
}

/// What else is true when one of Berth's windows comes to the foreground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    /// The desktop is in front (after Win+D): the tiles are above every window.
    pub desktop_in_front: bool,
    /// The secondary mouse button was held when the window came to the foreground.
    pub secondary_down: bool,
    /// The window in front now, by the time the answer is computed.
    pub in_front: Option<WindowHandle>,
}

/// What to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Leave everything as it is.
    Nothing,
    /// Put `tile` back at the bottom of the z-order, then give the foreground to
    /// `give_back`, when there is one.
    ReturnTile {
        /// The tile that took the foreground.
        tile: WindowHandle,
        /// The window that had the foreground before.
        give_back: Option<WindowHandle>,
    },
}

/// The last window, other than a tile or the menu, that had the foreground.
#[derive(Debug, Default)]
pub struct Foreground {
    previous: Option<WindowHandle>,
}

impl Foreground {
    /// A window of another program came to the foreground: it is the one a tile hands
    /// the foreground back to.
    pub fn foreign(&mut self, window: WindowHandle) {
        self.previous = Some(window);
    }

    /// One of Berth's windows came to the foreground.
    ///
    /// A press on a tile makes its webview the foreground window, despite
    /// `WS_EX_NOACTIVATE`, which also lifts it above the windows it overlaps. On the
    /// desktop layer the tile goes back down and the window that had the foreground gets
    /// it back. Except:
    /// - while the desktop is in front, the tiles are above everything anyway (Win+D);
    /// - on a right-click, the tile menu takes the focus next and hands it back on close;
    /// - once the tile has lost the foreground again, the user has moved on.
    ///
    /// The settings window is remembered like another program's window: a press on a tile
    /// while it is in front gives it back.
    pub fn own(&mut self, window: OwnWindow, moment: Moment) -> Answer {
        match window {
            OwnWindow::Settings(settings) => {
                self.previous = Some(settings);
                Answer::Nothing
            }
            OwnWindow::Other => Answer::Nothing,
            OwnWindow::Tile(tile) => {
                if moment.desktop_in_front || moment.secondary_down || moment.in_front != Some(tile)
                {
                    return Answer::Nothing;
                }
                Answer::ReturnTile {
                    tile,
                    give_back: self.previous,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EDITOR: WindowHandle = WindowHandle(0x100);
    const TILE: WindowHandle = WindowHandle(0x200);
    const SETTINGS: WindowHandle = WindowHandle(0x300);
    const DESKTOP: WindowHandle = WindowHandle(0x400);

    /// A left press on the desktop layer: the tile is in front.
    fn left_press() -> Moment {
        Moment {
            desktop_in_front: false,
            secondary_down: false,
            in_front: Some(TILE),
        }
    }

    #[test]
    fn a_pressed_tile_goes_back_down_and_hands_the_foreground_back() {
        let mut f = Foreground::default();
        f.foreign(EDITOR);
        assert_eq!(
            f.own(OwnWindow::Tile(TILE), left_press()),
            Answer::ReturnTile {
                tile: TILE,
                give_back: Some(EDITOR)
            }
        );
    }

    #[test]
    fn the_latest_foreign_window_gets_the_foreground_back() {
        let mut f = Foreground::default();
        f.foreign(DESKTOP);
        f.foreign(EDITOR);
        assert_eq!(
            f.own(OwnWindow::Tile(TILE), left_press()),
            Answer::ReturnTile {
                tile: TILE,
                give_back: Some(EDITOR)
            }
        );
    }

    #[test]
    fn without_a_previous_window_the_tile_still_goes_back_down() {
        let mut f = Foreground::default();
        assert_eq!(
            f.own(OwnWindow::Tile(TILE), left_press()),
            Answer::ReturnTile {
                tile: TILE,
                give_back: None
            }
        );
    }

    #[test]
    fn while_the_desktop_is_in_front_the_tiles_stay_above() {
        let mut f = Foreground::default();
        f.foreign(DESKTOP);
        let moment = Moment {
            desktop_in_front: true,
            ..left_press()
        };
        assert_eq!(f.own(OwnWindow::Tile(TILE), moment), Answer::Nothing);
    }

    #[test]
    fn a_right_click_is_left_to_the_menu() {
        let mut f = Foreground::default();
        f.foreign(EDITOR);
        let moment = Moment {
            secondary_down: true,
            ..left_press()
        };
        assert_eq!(f.own(OwnWindow::Tile(TILE), moment), Answer::Nothing);
    }

    #[test]
    fn a_tile_no_longer_in_front_is_left_alone() {
        let mut f = Foreground::default();
        f.foreign(EDITOR);
        let moment = Moment {
            in_front: Some(EDITOR),
            ..left_press()
        };
        assert_eq!(f.own(OwnWindow::Tile(TILE), moment), Answer::Nothing);
    }

    #[test]
    fn a_press_on_a_tile_gives_the_settings_window_back() {
        let mut f = Foreground::default();
        f.foreign(EDITOR);
        assert_eq!(
            f.own(OwnWindow::Settings(SETTINGS), left_press()),
            Answer::Nothing
        );
        assert_eq!(
            f.own(OwnWindow::Tile(TILE), left_press()),
            Answer::ReturnTile {
                tile: TILE,
                give_back: Some(SETTINGS)
            }
        );
    }

    #[test]
    fn the_menu_changes_nothing_and_is_never_handed_the_foreground() {
        let mut f = Foreground::default();
        f.foreign(EDITOR);
        assert_eq!(f.own(OwnWindow::Other, left_press()), Answer::Nothing);
        assert_eq!(
            f.own(OwnWindow::Tile(TILE), left_press()),
            Answer::ReturnTile {
                tile: TILE,
                give_back: Some(EDITOR)
            }
        );
    }
}
