//! Rules every stored dock list obeys.
//!
//! It does not decide where an app is pinned; the core's intents do.

use std::collections::HashSet;

use super::{AppKey, DockEntry};

/// Cleans a dock list: no separator first, last or right after another, no
/// key twice (the first one stays), a single [`DockEntry::Files`] slot, and no
/// app pinned under `files_key` once that slot exists, since the slot stands
/// for it.
pub fn normalize(entries: Vec<DockEntry>, files_key: &AppKey) -> Vec<DockEntry> {
    let has_files = entries.contains(&DockEntry::Files);
    let mut seen = HashSet::new();
    let mut files_seen = false;
    let mut out: Vec<DockEntry> = Vec::with_capacity(entries.len());
    for entry in entries {
        match &entry {
            DockEntry::App { key, .. } => {
                if !(has_files && key == files_key) && seen.insert(key.clone()) {
                    out.push(entry);
                }
            }
            DockEntry::Files => {
                if !std::mem::replace(&mut files_seen, true) {
                    out.push(entry);
                }
            }
            DockEntry::Separator => {
                if matches!(out.last(), Some(DockEntry::App { .. } | DockEntry::Files)) {
                    out.push(entry);
                }
            }
        }
    }
    if out.last() == Some(&DockEntry::Separator) {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(k: &str) -> DockEntry {
        DockEntry::App {
            key: AppKey(k.into()),
            name: k.to_uppercase(),
            target: format!("C:\\{k}.exe"),
        }
    }

    const SEP: DockEntry = DockEntry::Separator;

    fn none() -> AppKey {
        AppKey("none".into())
    }

    #[test]
    fn separators_are_normalized() {
        let got = normalize(vec![SEP, app("a"), SEP, SEP, app("b"), SEP], &none());
        assert_eq!(got, vec![app("a"), SEP, app("b")]);
    }

    #[test]
    fn duplicate_keys_keep_the_first() {
        let mut later = app("a");
        if let DockEntry::App { name, .. } = &mut later {
            *name = "Other".into();
        }
        let got = normalize(vec![app("a"), app("b"), later, SEP, app("c")], &none());
        assert_eq!(got, vec![app("a"), app("b"), SEP, app("c")]);
    }

    #[test]
    fn normalize_keeps_one_files_slot_and_drops_its_duplicate_pin() {
        let x = AppKey("x".into());
        let got = normalize(
            vec![app("x"), DockEntry::Files, SEP, DockEntry::Files, app("x")],
            &x,
        );
        assert_eq!(got, vec![DockEntry::Files]);
    }

    #[test]
    fn separator_may_follow_the_files_slot() {
        let list = vec![DockEntry::Files, SEP, app("a")];
        assert_eq!(normalize(list.clone(), &none()), list);
    }

    #[test]
    fn without_the_slot_the_managers_pin_stays() {
        let x = AppKey("x".into());
        assert_eq!(normalize(vec![app("x")], &x), vec![app("x")]);
    }
}
