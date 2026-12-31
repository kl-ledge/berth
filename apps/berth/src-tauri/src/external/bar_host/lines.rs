//! The lines that the views of the bar give, on their way to the core: one a second and widget
//! at most, since each goes to every window. A line may be private: nothing here prints one.

use std::collections::BTreeMap;
use std::time::Instant;

use berth_core::external::pace::Pace;
use berth_core::layout::WidgetKind;
use serde_json::Value;

/// A line, and the view that gave it.
pub struct Given {
    pub revision: u32,
    pub attempt: u32,
    pub line: Value,
}

/// What to do with a line just given.
pub enum Turn {
    /// It goes to the core now.
    Now(Given),
    /// It is kept: ask for it with [`Lines::due`] then.
    At(Instant),
    /// It is kept in place of an older one, which somebody will ask for already.
    Kept,
}

/// What is known of the lines of each widget.
#[derive(Default)]
pub struct Lines(BTreeMap<WidgetKind, One>);

#[derive(Default)]
struct One {
    pace: Pace,
    /// The last that came too soon.
    held: Option<Given>,
    /// Whether the log said that its lines are wrong.
    told: bool,
}

impl Lines {
    /// The view of `kind` gives a line at `now`. Only one that still runs: a late line of a
    /// former view would take the place of the one held.
    pub fn give(&mut self, kind: &WidgetKind, given: Given, now: Instant) -> Turn {
        let one = self.0.entry(kind.clone()).or_default();
        if one.held.replace(given).is_some() {
            return Turn::Kept;
        }
        if let Some(next) = one.pace.closed_until(now) {
            return Turn::At(next);
        }
        one.pace.passed(now);
        one.held.take().map_or(Turn::Kept, Turn::Now)
    }

    /// The line of `kind` that waited, if it may go at `now`.
    pub fn due(&mut self, kind: &WidgetKind, now: Instant) -> Option<Given> {
        let one = self.0.get_mut(kind)?;
        if one.pace.closed_until(now).is_some() {
            return None;
        }
        let held = one.held.take()?;
        one.pace.passed(now);
        Some(held)
    }

    /// The last line of `kind` was `good` or not. Returns whether to log it: a wrong one, once
    /// until a good one comes.
    pub fn is_news(&mut self, kind: &WidgetKind, good: bool) -> bool {
        let one = self.0.entry(kind.clone()).or_default();
        let told = std::mem::replace(&mut one.told, !good);
        !good && !told
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;

    use super::*;

    fn kind(id: &str) -> WidgetKind {
        WidgetKind::parse(id).unwrap()
    }

    fn given(line: u32) -> Given {
        Given {
            revision: 1,
            attempt: 0,
            line: json!(line),
        }
    }

    #[test]
    fn a_faster_view_keeps_its_last_line_and_it_arrives() {
        let (mut lines, jours, start) = (Lines::default(), kind("jours"), Instant::now());
        let at = |ms| start + Duration::from_millis(ms);
        let first = lines.give(&jours, given(1), start);
        assert!(matches!(first, Turn::Now(Given { line, .. }) if line == json!(1)));
        let second = lines.give(&jours, given(2), at(50));
        assert!(matches!(second, Turn::At(when) if when == at(1000)));
        assert!(matches!(lines.give(&jours, given(3), at(100)), Turn::Kept));
        assert!(lines.due(&jours, at(999)).is_none(), "too soon");
        assert_eq!(lines.due(&jours, at(1000)).unwrap().line, json!(3));
        assert!(lines.due(&jours, at(1000)).is_none(), "once");
        // The one that waited counts too.
        let next = lines.give(&jours, given(4), at(1500));
        assert!(matches!(next, Turn::At(when) if when == at(2000)));
    }

    #[test]
    fn two_widgets_do_not_slow_each_other_down() {
        let (mut lines, now) = (Lines::default(), Instant::now());
        for id in ["jours", "disque"] {
            assert!(matches!(lines.give(&kind(id), given(1), now), Turn::Now(_)));
        }
        lines.give(&kind("jours"), given(2), now);
        let later = now + Duration::from_secs(1);
        assert!(lines.due(&kind("disque"), later).is_none());
        assert!(lines.due(&kind("jours"), later).is_some());
    }

    #[test]
    fn a_wrong_line_is_told_once_until_a_good_one_comes() {
        let (mut lines, jours) = (Lines::default(), kind("jours"));
        assert!(!lines.is_news(&jours, true));
        assert!(lines.is_news(&jours, false));
        assert!(!lines.is_news(&jours, false));
        assert!(lines.is_news(&kind("disque"), false), "each its own");
        assert!(!lines.is_news(&jours, true));
        assert!(lines.is_news(&jours, false));
    }
}
