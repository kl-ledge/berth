//! Opening counters that break ties between equally good matches.
//!
//! It holds and (de)serializes the counters; it never reads or writes a file
//! and never decides how counters influence ranking.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Version of the serialized counters; a file of another version is discarded.
pub const USAGE_VERSION: u32 = 1;

/// How many times each result key (`app:…`, `setting:…`) was opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// Schema version, always [`USAGE_VERSION`] once loaded.
    pub version: u32,
    /// Opening count per result key.
    pub counts: BTreeMap<String, u32>,
}

impl Default for Usage {
    fn default() -> Self {
        Usage {
            version: USAGE_VERSION,
            counts: BTreeMap::new(),
        }
    }
}

impl Usage {
    /// Parses counters; `None` for unreadable text or another version.
    ///
    /// Counters are a convenience: the caller replaces `None` with empty counters rather
    /// than failing to start.
    pub fn from_json(text: &str) -> Option<Usage> {
        serde_json::from_str::<Usage>(text)
            .ok()
            .filter(|u| u.version == USAGE_VERSION)
    }

    /// Serializes the counters as JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| String::from("{}"))
    }

    /// Returns how many times `key` was opened.
    pub fn count(&self, key: &str) -> u32 {
        self.counts.get(key).copied().unwrap_or(0)
    }

    /// Adds one opening of `key`, saturating at `u32::MAX`.
    pub fn record(&mut self, key: &str) {
        let slot = self.counts.entry(key.to_owned()).or_insert(0);
        *slot = slot.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_round_trips() {
        let mut u = Usage::default();
        u.record("app:steam");
        u.record("app:steam");
        let back = Usage::from_json(&u.to_json()).unwrap();
        assert_eq!(back, u);
        assert_eq!(back.count("app:steam"), 2);
        assert_eq!(back.count("app:none"), 0);
    }

    #[test]
    fn unreadable_usage_is_refused() {
        for text in ["", "{", r#"{"version":9,"counts":{}}"#] {
            assert_eq!(Usage::from_json(text), None);
        }
    }

    #[test]
    fn record_saturates() {
        let mut u = Usage::default();
        u.counts.insert("k".into(), u32::MAX);
        u.record("k");
        assert_eq!(u.count("k"), u32::MAX);
    }
}
