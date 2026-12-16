//! When the live pictures of the preview's cards appear: DWM draws them over the view,
//! outside its transforms, so each one waits until its card has landed ([`draw_later`]).

use std::rc::Rc;
use std::time::Duration;

use berth_core::motion::{
    cascade_delay_ms, MotionLevel, CASCADE_CARD_MS, DUR_FADE_MS, DUR_RISE_MS,
};
use berth_shell::Thumbnail;
use tauri::AppHandle;

use super::{later, PREVIEW};
use crate::log;

/// The milliseconds the picture of card `index` (0 first, in the content's order) waits
/// after the panel is shown at `level`: the card's rise and its place in the cascade under
/// `Full`, the fade under `Reduced`, nothing under `None`.
pub fn picture_delay(index: usize, level: MotionLevel) -> u32 {
    match level {
        MotionLevel::Full => {
            let index = u32::try_from(index).unwrap_or(u32::MAX);
            DUR_RISE_MS.saturating_add(cascade_delay_ms(index, CASCADE_CARD_MS, level))
        }
        MotionLevel::Reduced => DUR_FADE_MS,
        MotionLevel::None => 0,
    }
}

/// The milliseconds the picture of card `index` waits after the panel is shown at `level`:
/// [`picture_delay`] when the panel `enters` (a new hover), nothing for a refreshed
/// content of the hover on screen, whose cards are already there.
pub fn card_picture_delay(index: usize, level: MotionLevel, enters: bool) -> u32 {
    if enters {
        picture_delay(index, level)
    } else {
        0
    }
}

/// Draws the picture of window `id` at `rect`, if it has one.
pub(super) fn draw(pictures: &[(u32, Thumbnail)], id: u32, rect: (i32, i32, i32, i32)) {
    let picture = pictures.iter().find(|(p, _)| *p == id).map(|(_, p)| p);
    if let Some(Err(e)) = picture.map(|picture| picture.show(rect)) {
        log::line(&format!("preview: picture not drawn: {e}"));
    }
}

/// Draws the picture of window `id` at `rect` after `delay_ms`, if `opening` is still the
/// panel's opening by then: a picture never lands on a panel that closed or moved on.
pub(super) fn draw_later(
    app: &AppHandle,
    opening: u32,
    id: u32,
    rect: (i32, i32, i32, i32),
    delay_ms: u32,
) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(delay_ms.into())).await;
        later(&app, move |_| {
            let pictures = PREVIEW.with_borrow(|p| {
                let panel = p.panel.as_ref()?;
                let current = p.opening == opening && panel.content.opening == opening;
                current.then(|| Rc::clone(&panel.pictures))
            });
            if let Some(pictures) = pictures {
                draw(&pictures, id, rect);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_land_with_their_card() {
        let full: Vec<u32> = (0..3)
            .map(|i| picture_delay(i, MotionLevel::Full))
            .collect();
        assert_eq!(full, [260, 310, 360]);
        assert_eq!(picture_delay(2, MotionLevel::Reduced), 150);
        assert_eq!(picture_delay(2, MotionLevel::None), 0);
    }

    #[test]
    fn a_refreshed_content_draws_its_pictures_at_once() {
        assert_eq!(card_picture_delay(1, MotionLevel::Full, true), 310);
        assert_eq!(card_picture_delay(1, MotionLevel::Full, false), 0);
        assert_eq!(card_picture_delay(0, MotionLevel::Reduced, false), 0);
    }
}
