//! What the dock shows: pinned entries merged with the running apps.
//!
//! It does not find running apps or render icons; it only orders and flags.

use serde::{Deserialize, Serialize};

use crate::layout::MonitorId;

use super::{AppKey, DockEntry, FilesSlot};

/// One open window of a running app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningWindow {
    /// The monitor holding most of it; `None` when unknown.
    pub monitor: Option<MonitorId>,
    /// Whether it asks for attention.
    pub attention: bool,
}

/// An app with at least one open window, as the shell reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningApp {
    /// Stable identity, the same a pinned entry would have.
    pub key: AppKey,
    /// Name shown to the user.
    pub name: String,
    /// What launching the app opens, kept to pin it.
    pub target: String,
    /// Identifier of the rendered icon, when one has been produced.
    pub icon_id: Option<String>,
    /// Its open windows.
    pub windows: Vec<RunningWindow>,
    /// Whether this is the pending UAC prompt, not an app.
    pub prompt: bool,
}

impl RunningApp {
    /// Whether one of its windows asks for attention.
    pub fn attention(&self) -> bool {
        self.windows.iter().any(|w| w.attention)
    }
}

/// One slot of the dock as a view draws it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DockItemView {
    /// A pinned or running app.
    #[serde(rename_all = "camelCase")]
    App {
        /// Stable identity, what dock intents take.
        key: AppKey,
        /// Name shown to the user.
        name: String,
        /// Identifier of the rendered icon, when one exists.
        icon_id: Option<String>,
        /// Whether the app is pinned.
        pinned: bool,
        /// Whether the app has an open window.
        running: bool,
        /// Whether the app is in front.
        active: bool,
        /// Whether a user separator follows it.
        separator_after: bool,
        /// Whether it is the file manager's permanent slot.
        files: bool,
        /// Whether a window of the app asks for attention.
        attention: bool,
        /// Whether this is the pending UAC prompt, not an app.
        prompt: bool,
    },
    /// A divider.
    #[serde(rename_all = "camelCase")]
    Separator {
        /// False for the automatic separator before unpinned running apps.
        removable: bool,
        /// The pinned app it follows; `None` for the automatic one.
        after: Option<AppKey>,
    },
}

/// The slots of a secondary dock that filters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenDock {
    /// The monitor the dock belongs to.
    pub monitor: MonitorId,
    /// Its slots from left to right.
    pub items: Vec<DockItemView>,
}

/// Everything the docks render.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockView {
    /// Slots from left to right with every open app: the primary dock's, and those of any
    /// dock without an entry in `screens`.
    pub items: Vec<DockItemView>,
    /// The docks that show only their own screen's open apps, in dock order; empty when
    /// every dock shows them all.
    pub screens: Vec<ScreenDock>,
    /// Dock scale in percent.
    pub pct: u16,
    /// Gap between icons in pixels.
    pub gap: u16,
    /// Whether icons grow under the pointer.
    pub magnify: bool,
}

/// Merges the pinned `entries` (expected normalized) with the `running` apps.
///
/// Pinned entries come first in their order, user separators included; then
/// the running apps that are not pinned, in the order of `running`, preceded
/// by an automatic separator when pinned entries come before them. A running app shows its own icon; a pinned one
/// without it (closed, or its icon not produced yet) shows what `icons` gives.
/// The [`DockEntry::Files`] entry shows as the pinned app described by `files`.
pub fn dock_view(
    entries: &[DockEntry],
    files: &FilesSlot,
    running: &[RunningApp],
    active: Option<&AppKey>,
    icons: &dyn Fn(&AppKey) -> Option<String>,
) -> Vec<DockItemView> {
    let running_of = |key: &AppKey| running.iter().find(|r| &r.key == key);
    let mut items = Vec::with_capacity(entries.len() + running.len() + 1);
    let mut last_pinned: Option<&AppKey> = None;
    for (i, entry) in entries.iter().enumerate() {
        let (key, name, is_files) = match entry {
            DockEntry::App { key, name, .. } => (key, name, false),
            DockEntry::Files => (&files.key, &files.name, true),
            DockEntry::Separator => {
                items.push(DockItemView::Separator {
                    removable: true,
                    after: last_pinned.cloned(),
                });
                continue;
            }
        };
        let open = running_of(key);
        items.push(DockItemView::App {
            key: key.clone(),
            name: name.clone(),
            icon_id: open.and_then(|r| r.icon_id.clone()).or_else(|| icons(key)),
            pinned: true,
            running: open.is_some(),
            active: active == Some(key),
            separator_after: entries.get(i + 1) == Some(&DockEntry::Separator),
            files: is_files,
            attention: open.is_some_and(RunningApp::attention),
            prompt: open.is_some_and(|r| r.prompt),
        });
        last_pinned = Some(key);
    }
    let is_pinned = |key: &AppKey| {
        entries.iter().any(|e| match e {
            DockEntry::App { key: k, .. } => k == key,
            DockEntry::Files => &files.key == key,
            DockEntry::Separator => false,
        })
    };
    let mut unpinned = running.iter().filter(|r| !is_pinned(&r.key)).peekable();
    if !items.is_empty() && unpinned.peek().is_some() {
        items.push(DockItemView::Separator {
            removable: false,
            after: None,
        });
    }
    items.extend(unpinned.map(|r| DockItemView::App {
        key: r.key.clone(),
        name: r.name.clone(),
        icon_id: r.icon_id.clone(),
        pinned: false,
        running: true,
        active: active == Some(&r.key),
        separator_after: false,
        files: false,
        attention: r.attention(),
        prompt: r.prompt,
    }));
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(k: &str) -> AppKey {
        AppKey(k.into())
    }

    fn pinned(k: &str) -> DockEntry {
        DockEntry::App {
            key: key(k),
            name: k.to_uppercase(),
            target: format!("C:\\{k}.exe"),
        }
    }

    fn open(k: &str) -> RunningApp {
        RunningApp {
            key: key(k),
            name: k.to_uppercase(),
            target: format!("C:\\{k}.exe"),
            icon_id: Some(format!("run-{k}")),
            windows: vec![RunningWindow {
                monitor: None,
                attention: false,
            }],
            prompt: false,
        }
    }

    fn no_icons(_: &AppKey) -> Option<String> {
        None
    }

    fn app(k: &str, pinned: bool, running: bool, active: bool, sep: bool) -> DockItemView {
        DockItemView::App {
            key: key(k),
            name: k.to_uppercase(),
            icon_id: running.then(|| format!("run-{k}")),
            pinned,
            running,
            active,
            separator_after: sep,
            files: false,
            attention: false,
            prompt: false,
        }
    }

    fn slot() -> FilesSlot {
        FilesSlot {
            key: key("x"),
            name: "Total Commander".into(),
            target: "C:\\x.exe".into(),
        }
    }

    fn entries() -> Vec<DockEntry> {
        vec![pinned("a"), DockEntry::Separator, pinned("b")]
    }

    #[test]
    fn pinned_then_auto_separator_then_running() {
        let got = dock_view(
            &entries(),
            &slot(),
            &[open("b"), open("c")],
            None,
            &no_icons,
        );
        assert_eq!(
            got,
            vec![
                app("a", true, false, false, true),
                DockItemView::Separator {
                    removable: true,
                    after: Some(key("a")),
                },
                app("b", true, true, false, false),
                DockItemView::Separator {
                    removable: false,
                    after: None,
                },
                app("c", false, true, false, false),
            ]
        );
    }

    #[test]
    fn no_auto_separator_without_unpinned_running() {
        let got = dock_view(&entries(), &slot(), &[open("b")], None, &no_icons);
        assert_eq!(got.len(), 3);
        assert!(!got.iter().any(|i| matches!(
            i,
            DockItemView::Separator {
                removable: false,
                ..
            }
        )));
    }

    #[test]
    fn no_auto_separator_without_pinned_apps() {
        let got = dock_view(&[], &slot(), &[open("c")], None, &no_icons);
        assert_eq!(got, vec![app("c", false, true, false, false)]);
    }

    #[test]
    fn active_and_running_flags() {
        let c = key("c");
        let got = dock_view(
            &entries(),
            &slot(),
            &[open("b"), open("c")],
            Some(&c),
            &no_icons,
        );
        assert_eq!(got[0], app("a", true, false, false, true));
        assert_eq!(got[2], app("b", true, true, false, false));
        assert_eq!(got[4], app("c", false, true, true, false));
    }

    #[test]
    fn a_closed_pinned_app_stays_without_a_dot() {
        let icons = |k: &AppKey| Some(format!("pin-{}", k.0));
        let got = dock_view(&[pinned("a")], &slot(), &[], None, &icons);
        assert_eq!(
            got,
            vec![DockItemView::App {
                key: key("a"),
                name: "A".into(),
                icon_id: Some("pin-a".into()),
                pinned: true,
                running: false,
                active: false,
                separator_after: false,
                files: false,
                attention: false,
                prompt: false,
            }]
        );
    }

    #[test]
    fn files_slot_shows_as_a_pinned_app() {
        let entries = [DockEntry::Files, pinned("a")];
        let got = dock_view(&entries, &slot(), &[open("x")], None, &no_icons);
        assert_eq!(
            got,
            vec![
                DockItemView::App {
                    key: key("x"),
                    name: "Total Commander".into(),
                    icon_id: Some("run-x".into()),
                    pinned: true,
                    running: true,
                    active: false,
                    separator_after: false,
                    files: true,
                    attention: false,
                    prompt: false,
                },
                app("a", true, false, false, false),
            ]
        );
    }

    #[test]
    fn items_serialize_in_camel_case() {
        let json = serde_json::to_value(app("a", true, true, false, true)).unwrap();
        assert_eq!(json["kind"], "app");
        assert_eq!(json["iconId"], "run-a");
        assert_eq!(json["separatorAfter"], true);
        let sep = DockItemView::Separator {
            removable: false,
            after: None,
        };
        assert_eq!(
            serde_json::to_value(sep).unwrap(),
            serde_json::json!({"kind": "separator", "removable": false, "after": null})
        );
    }
}
