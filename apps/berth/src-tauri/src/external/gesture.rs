//! The gestures an external widget's view announces: a press, a right click, the pointer
//! entering and leaving.
//!
//! The view can forge them (ADR 0022), so each is checked against the mouse as Windows sees
//! it ([`allowed`]), and does nothing otherwise. The checks may wait for the application
//! under the pointer: never call these on the main thread.

use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use berth_core::external::gesture::allowed;
use berth_core::layout::InstanceId;
use berth_shell::{button_down, pointer_over, Button, WindowHandle};
use tauri::{AppHandle, Manager};

use crate::menu::{self, MenuTarget};
use crate::windows::Tiles;
use crate::{drag, pill};

/// The last right press accepted, and its tile; it opens one menu.
#[derive(Default)]
pub struct RightPress(Mutex<Option<(InstanceId, Instant)>>);

impl RightPress {
    fn arm(&self, id: InstanceId) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some((id, Instant::now()));
    }

    /// When the last right press was accepted, if it was on tile `id`; forgets it.
    fn take(&self, id: InstanceId) -> Option<Instant> {
        let mut armed = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        armed.take_if(|(tile, _)| *tile == id).map(|(_, at)| at)
    }
}

/// The button the DOM calls `number`.
fn button_of(number: u8) -> Option<Button> {
    match number {
        0 => Some(Button::Primary),
        1 => Some(Button::Middle),
        2 => Some(Button::Secondary),
        _ => None,
    }
}

fn window_of(app: &AppHandle, id: InstanceId) -> Option<WindowHandle> {
    app.state::<Tiles>().handle(id)
}

/// The view of tile `id` announces a press of `button`, as the DOM numbers it, outside its
/// own buttons. As on any tile, it closes an open menu and the primary button drags; the
/// secondary one lets [`menu`] open.
pub fn press(app: &AppHandle, id: InstanceId, button: u8) {
    let (Some(button), Some(window)) = (button_of(button), window_of(app, id)) else {
        return;
    };
    // The button first: it may be released any moment.
    if !allowed(button_down(button), pointer_over(window), None) {
        return;
    }
    if button == Button::Secondary {
        app.state::<RightPress>().arm(id);
        return;
    }
    menu::later(app, menu::close);
    if button == Button::Primary {
        // A refusal (layout locked) leaves the tile where it is; nothing to show.
        let _ = drag::grab(app, id);
    }
}

/// The view of tile `id` announces a right click, which comes when the button is released:
/// opens the tile's menu if [`press`] accepted a right press there shortly before.
pub fn menu(app: &AppHandle, id: InstanceId) {
    let Some(window) = window_of(app, id) else {
        return;
    };
    let armed = app.state::<RightPress>().take(id);
    if allowed(false, pointer_over(window), armed.map(|at| at.elapsed())) {
        menu::later(app, move |app| menu::open(app, MenuTarget::Tile { id }));
    }
}

/// The view of tile `id` announces the pointer entering (`over`) or leaving, for the size
/// pill. Leaving is believed: a forged one only hides the pill, and a true one may come while
/// the pointer is still on the tile's margin.
pub fn hover(app: &AppHandle, id: InstanceId, over: bool) {
    if !over || window_of(app, id).is_some_and(pointer_over) {
        pill::tile_hover(app, id, over);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_right_press_opens_one_menu_on_its_own_tile() {
        let press = RightPress::default();
        assert_eq!(press.take(InstanceId(1)), None);
        press.arm(InstanceId(1));
        assert_eq!(press.take(InstanceId(2)), None);
        assert!(press.take(InstanceId(1)).is_some());
        assert_eq!(press.take(InstanceId(1)), None);
    }

    #[test]
    fn only_the_three_buttons_of_a_mouse_are_known() {
        assert_eq!(button_of(0), Some(Button::Primary));
        assert_eq!(button_of(1), Some(Button::Middle));
        assert_eq!(button_of(2), Some(Button::Secondary));
        assert_eq!(button_of(3), None);
    }
}
