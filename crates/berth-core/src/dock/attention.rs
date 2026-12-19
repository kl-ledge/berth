//! Which windows ask for attention, as the native taskbar would flash their buttons.
//!
//! A window enters when it flashes and leaves when it comes to the front or is gone,
//! never when the flash stops: Windows tells that end with the same message as a title
//! change, which an application sends as it flashes. This module neither listens to
//! Windows nor decides how the dock shows the request.

/// The windows asking for attention, raw handles of root windows, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attention {
    windows: Vec<isize>,
}

impl Attention {
    /// Records a flash of `window`; ignored when it is `front`, already in sight. Returns
    /// whether the set changed.
    pub fn flash(&mut self, window: isize, front: Option<isize>) -> bool {
        if front == Some(window) || self.windows.contains(&window) {
            return false;
        }
        self.windows.push(window);
        true
    }

    /// Forgets `front`, now in front. Returns whether the set changed.
    pub fn seen(&mut self, front: Option<isize>) -> bool {
        let Some(front) = front else { return false };
        self.retain_alive(|w| w != front)
    }

    /// Keeps only the windows `alive` says still exist. Returns whether the set changed.
    pub fn retain_alive(&mut self, alive: impl Fn(isize) -> bool) -> bool {
        let before = self.windows.len();
        self.windows.retain(|&w| alive(w));
        self.windows.len() != before
    }

    /// Whether one of `windows` asks for attention.
    pub fn any_of(&self, windows: &[isize]) -> bool {
        windows.iter().any(|w| self.windows.contains(w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flashing_twice_keeps_one_entry_and_front_clears_it() {
        let mut a = Attention::default();
        assert!(a.flash(7, Some(1)));
        assert!(!a.flash(7, Some(1)));
        assert!(a.any_of(&[3, 7]));
        assert!(!a.seen(Some(1)));
        assert!(a.seen(Some(7)));
        assert!(!a.any_of(&[7]));
    }

    #[test]
    fn a_flash_for_the_window_in_front_is_ignored() {
        let mut a = Attention::default();
        assert!(!a.flash(7, Some(7)));
        assert!(!a.any_of(&[7]));
    }

    #[test]
    fn a_destroyed_window_is_forgotten() {
        let mut a = Attention::default();
        a.flash(7, None);
        a.flash(8, None);
        assert!(a.retain_alive(|w| w == 8));
        assert!(!a.any_of(&[7]) && a.any_of(&[8]));
        assert!(!a.retain_alive(|w| w == 8));
    }
}
