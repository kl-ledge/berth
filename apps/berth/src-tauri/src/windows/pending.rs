//! What the next tile sync is asked to animate: written by a command inside its intent
//! (under the core lock, before the sync is posted), read by the sync on the main thread.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use berth_core::layout::InstanceId;

/// The animations asked for and not yet taken.
#[derive(Debug, Default)]
struct Pending {
    /// The next sync glides the tiles it moves.
    moves: bool,
    /// Tiles to be born, with the screen point each grows from.
    births: HashMap<InstanceId, (i32, i32)>,
}

/// What the next tile sync animates. Its lock guards these fields alone and is never held
/// across another lock or a window call.
#[derive(Debug, Default)]
pub struct TileMotion(Mutex<Pending>);

impl TileMotion {
    fn pending(&self) -> MutexGuard<'_, Pending> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The next sync glides the open tiles it moves (a resize asked for it).
    pub fn expect_moves(&self) {
        self.pending().moves = true;
    }

    /// Whether the sync should glide the tiles it moves; the request is spent.
    pub fn take_moves(&self) -> bool {
        std::mem::take(&mut self.pending().moves)
    }

    /// Tile `id`, once opened, grows from `center`.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "Task C5 asks for a birth when a widget is added")
    )]
    pub fn expect_birth(&self, id: InstanceId, center: (i32, i32)) {
        self.pending().births.insert(id, center);
    }

    /// Where tile `id` grows from, if its birth was asked for; the request is spent.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "Task C5 opens a born tile from it")
    )]
    pub fn take_birth(&self, id: InstanceId) -> Option<(i32, i32)> {
        self.pending().births.remove(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_moves_answers_once() {
        let motion = TileMotion::default();
        assert!(!motion.take_moves());
        motion.expect_moves();
        assert!(motion.take_moves());
        assert!(!motion.take_moves());
    }

    #[test]
    fn a_birth_is_taken_by_its_id_only() {
        let motion = TileMotion::default();
        motion.expect_birth(InstanceId(5), (10, 20));
        assert_eq!(motion.take_birth(InstanceId(4)), None);
        assert_eq!(motion.take_birth(InstanceId(5)), Some((10, 20)));
        assert_eq!(motion.take_birth(InstanceId(5)), None);
    }
}
