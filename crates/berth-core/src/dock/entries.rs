//! Rules every stored dock list obeys.
//!
//! It does not decide where an app is pinned; the core's intents do.

use std::collections::HashSet;

use super::DockEntry;

/// Cleans a dock list: no separator first, last or right after another, and
/// no key twice (the first one stays).
pub fn normalize(entries: Vec<DockEntry>) -> Vec<DockEntry> {
    let mut seen = HashSet::new();
    let mut out: Vec<DockEntry> = Vec::with_capacity(entries.len());
    for entry in entries {
        match &entry {
            DockEntry::App { key, .. } => {
                if seen.insert(key.clone()) {
                    out.push(entry);
                }
            }
            DockEntry::Separator => {
                if matches!(out.last(), Some(DockEntry::App { .. })) {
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
    use crate::dock::AppKey;

    fn app(k: &str) -> DockEntry {
        DockEntry::App {
            key: AppKey(k.into()),
            name: k.to_uppercase(),
            target: format!("C:\\{k}.exe"),
        }
    }

    const SEP: DockEntry = DockEntry::Separator;

    #[test]
    fn separators_are_normalized() {
        let got = normalize(vec![SEP, app("a"), SEP, SEP, app("b"), SEP]);
        assert_eq!(got, vec![app("a"), SEP, app("b")]);
    }

    #[test]
    fn duplicate_keys_keep_the_first() {
        let mut later = app("a");
        if let DockEntry::App { name, .. } = &mut later {
            *name = "Other".into();
        }
        let got = normalize(vec![app("a"), app("b"), later, SEP, app("c")]);
        assert_eq!(got, vec![app("a"), app("b"), SEP, app("c")]);
    }
}
