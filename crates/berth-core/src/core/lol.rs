//! The League of Legends settings page's intent on the core: the ranked queue
//! the tile shows.
//!
//! It never touches the layout lock: it guards widgets only.

use crate::lol::Queue;

use super::Core;

impl Core {
    /// Sets the ranked queue the League of Legends tile follows.
    pub fn set_lol_queue(&mut self, queue: Queue) {
        self.settings.lol.queue = queue;
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{core_with, monitor};
    use super::*;

    #[test]
    fn set_lol_queue_is_saved_and_published() {
        let mut c = core_with(vec![monitor("a", 1920, 1080, 1.0, true)]);
        assert_eq!(c.snapshot().settings.lol.queue, Queue::Solo);
        c.set_lol_queue(Queue::Flex);
        assert_eq!(c.snapshot().settings.lol.queue, Queue::Flex);
        assert_eq!(c.settings.lol.queue, Queue::Flex);
    }
}
