//! The pure part of a tile's glide: the resize's rectangle tween, where a born tile starts,
//! and which open tiles a sync moves and how. Nothing here reads a clock or moves a window.

use berth_core::layout::{InstanceId, Rect};
use berth_core::motion::{RectTween, Tween, DUR_RESIZE_MS, EASE_POP};

/// A tile's resize: from its rectangle to its new one, in 260 ms along `EASE_POP`.
pub fn resize(from: Rect, to: Rect) -> RectTween {
    RectTween::new(from, to, Tween::new(DUR_RESIZE_MS, EASE_POP))
}

/// Where a born tile starts: 30 % of `to`'s width and height, rounded, at least 1 pixel,
/// centred on `center` (the gallery card it was added from).
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Task C5 starts a born tile's glide from it")
)]
pub fn born_start(center: (i32, i32), to: Rect) -> Rect {
    let part = |v: i32| ((f64::from(v) * 0.3).round() as i32).max(1);
    let (w, h) = (part(to.w), part(to.h));
    Rect {
        x: center.0 - w / 2,
        y: center.1 - h / 2,
        w,
        h,
    }
}

/// How a sync moves one open tile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Move {
    /// At once, to this rectangle.
    Jump(InstanceId, Rect),
    /// Gliding from the first rectangle to the second.
    Glide(InstanceId, Rect, Rect),
}

impl Move {
    /// The tile it moves.
    pub fn id(&self) -> InstanceId {
        match *self {
            Move::Jump(id, _) | Move::Glide(id, _, _) => id,
        }
    }
}

/// The moves of the tiles open (`open`, where each stands) that the sync wants elsewhere
/// (`wanted`), in `wanted`'s order: one per tile in both lists whose rectangle differs, a
/// glide when `glide`, else a jump. A tile only in `wanted` is a new one, not a move.
pub fn plan_moves(
    open: &[(InstanceId, Rect)],
    wanted: &[(InstanceId, Rect)],
    glide: bool,
) -> Vec<Move> {
    wanted
        .iter()
        .filter_map(|&(id, to)| {
            let &(_, from) = open.iter().find(|(o, _)| *o == id)?;
            (from != to).then_some(if glide {
                Move::Glide(id, from, to)
            } else {
                Move::Jump(id, to)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use berth_core::motion::{lerp_rect, DUR_BORN_MS, EASE_BORN};

    use super::*;

    const fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    const FROM: Rect = r(0, 0, 142, 150);
    const TO: Rect = r(0, 0, 298, 150);

    #[test]
    fn a_resize_lands_exactly_on_its_target_at_260_ms() {
        let t = resize(FROM, TO);
        assert_eq!(t.at(260.0), TO);
        assert_eq!(t.at(1000.0), TO);
        assert_eq!(t.at(f64::NAN), TO);
        assert_eq!(t.at(-5.0), FROM);
        assert!(!t.done(259.9));
        assert!(t.done(260.0));
    }

    #[test]
    fn a_resize_follows_ease_pop() {
        assert_eq!(
            resize(FROM, TO).at(130.0),
            lerp_rect(FROM, TO, EASE_POP.ease(0.5))
        );
    }

    #[test]
    fn ease_pop_overshoots_a_growing_tile() {
        let t = resize(FROM, TO);
        assert!((0..=260).any(|ms| t.at(f64::from(ms)).w > 298));
    }

    #[test]
    fn a_born_tile_starts_at_30_percent_on_the_card_centre() {
        assert_eq!(
            born_start((500, 400), r(100, 100, 300, 200)),
            r(455, 370, 90, 60)
        );
        let tiny = born_start((0, 0), r(0, 0, 2, 2));
        assert_eq!((tiny.w, tiny.h), (1, 1));
    }

    #[test]
    fn sizes_never_drop_below_one_pixel() {
        let one = r(0, 0, 1, 1);
        let t = RectTween::new(one, one, Tween::new(DUR_BORN_MS, EASE_BORN));
        for ms in 0..=DUR_BORN_MS {
            let at = t.at(f64::from(ms));
            assert!(at.w >= 1 && at.h >= 1, "{at:?} at {ms} ms");
        }
    }

    const A: Rect = r(0, 0, 142, 150);
    const A2: Rect = r(0, 0, 298, 150);
    const B: Rect = r(156, 0, 142, 150);
    const B2: Rect = r(312, 0, 142, 150);
    const C: Rect = r(0, 164, 142, 150);

    fn open() -> Vec<(InstanceId, Rect)> {
        vec![(InstanceId(1), A), (InstanceId(2), B), (InstanceId(3), C)]
    }

    fn wanted() -> Vec<(InstanceId, Rect)> {
        vec![(InstanceId(1), A2), (InstanceId(2), B2), (InstanceId(3), C)]
    }

    #[test]
    fn a_resize_glides_every_tile_whose_rectangle_changed() {
        assert_eq!(
            plan_moves(&open(), &wanted(), true),
            vec![
                Move::Glide(InstanceId(1), A, A2),
                Move::Glide(InstanceId(2), B, B2)
            ]
        );
    }

    #[test]
    fn without_a_resize_tiles_jump() {
        assert_eq!(
            plan_moves(&open(), &wanted(), false),
            vec![Move::Jump(InstanceId(1), A2), Move::Jump(InstanceId(2), B2)]
        );
    }

    #[test]
    fn a_new_tile_is_not_a_move() {
        let mut wanted = wanted();
        wanted.push((InstanceId(4), r(0, 328, 142, 150)));
        for glide in [true, false] {
            let moves = plan_moves(&open(), &wanted, glide);
            assert!(moves.iter().all(|m| m.id() != InstanceId(4)), "{moves:?}");
            assert_eq!(moves.len(), 2);
        }
    }
}
