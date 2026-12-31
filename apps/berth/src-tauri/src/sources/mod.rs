//! Data sources of widgets: Rust code that feeds a widget kind and handles its actions.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use berth_core::layout::{InstanceId, WidgetKind};
use tauri::{AppHandle, Manager};

// new-widget: modules
mod aircraft;
mod ledge;
mod lol;
mod lol_image;
mod lol_link;
mod lol_refresh;
pub(crate) mod mercedes;
mod network;
mod publisher;
mod system;

pub use publisher::Publisher;

/// The Rust side of a widget kind: feeds its data and handles its actions.
pub trait Source: Send + Sync + 'static {
    /// The widget kind this source feeds, equal to the manifest's `kind`.
    fn kind(&self) -> &'static str;

    /// Runs the source; called once at startup on a dedicated OS thread, where
    /// blocking calls are allowed. Returns only when Berth quits.
    fn run(self: Arc<Self>, publisher: Publisher);

    /// Handles an action sent by the tile `tile` of this widget.
    ///
    /// # Errors
    ///
    /// A message the view logs; the default knows no action.
    ///
    /// # Returns
    ///
    /// The JSON answer the widget's `send` resolves with; `null` for an action with no result.
    fn action(
        &self,
        tile: InstanceId,
        name: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let _ = (tile, name, payload);
        Err("no actions".into())
    }

    /// Handles an action asked from the widget's entry in the top bar's menu,
    /// with no tile.
    ///
    /// # Errors
    ///
    /// A message the view logs; the default knows no bar action.
    ///
    /// # Returns
    ///
    /// The JSON answer; `null` for an action with no result.
    fn bar_action(
        &self,
        name: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let _ = (name, payload);
        Err("no bar actions".into())
    }
}

/// The sources Berth runs, one per widget kind that has one.
pub fn all() -> Vec<Arc<dyn Source>> {
    vec![
        Arc::new(system::SystemSource),
        Arc::new(network::NetworkSource),
        Arc::new(aircraft::AircraftSource),
        Arc::new(lol::LolSource::new()),
        Arc::new(mercedes::MercedesSource::new()),
        Arc::new(ledge::LedgeSource::new()),
        Arc::new(ledge::MissionsSource::new()),
        // new-widget: sources
    ]
}

/// The source of widget kind `kind`, if there is one.
pub fn find<'a>(sources: &'a [Arc<dyn Source>], kind: &str) -> Option<&'a Arc<dyn Source>> {
    sources.iter().find(|source| source.kind() == kind)
}

/// Tauri state: the sources, shared with the commands that route actions.
pub struct Sources(pub Vec<Arc<dyn Source>>);

/// Manages the [`Sources`] state and runs each source on its own OS thread; a
/// panic ends that source only and is logged.
pub fn start(app: &AppHandle) {
    let sources = all();
    let mut first: Option<Publisher> = None;
    for source in &sources {
        let Some(kind) = WidgetKind::parse(source.kind()) else {
            crate::log::line(&format!("source {}: not a widget kind", source.kind()));
            continue;
        };
        let name = source.kind();
        // One gate for them all.
        let publisher = match &first {
            Some(first) => first.beside(kind),
            None => first.insert(Publisher::new(app.clone(), kind)).clone(),
        };
        let source = Arc::clone(source);
        let spawned = std::thread::Builder::new()
            .name(format!("berth-source-{name}"))
            .spawn(move || {
                let run = std::panic::catch_unwind(AssertUnwindSafe(|| source.run(publisher)));
                if run.is_err() {
                    crate::log::line(&format!("source {name}: panicked"));
                }
            });
        if let Err(e) = spawned {
            crate::log::line(&format!("source {name}: {e}"));
        }
    }
    app.manage(Sources(sources));
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use berth_core::layout::InstanceId;

    use super::{all, find, Publisher, Source};

    struct Fake(&'static str);

    impl Source for Fake {
        fn kind(&self) -> &'static str {
            self.0
        }
        fn run(self: Arc<Self>, _publisher: Publisher) {}
    }

    #[test]
    fn find_matches_a_source_by_its_kind() {
        let sources: Vec<Arc<dyn Source>> = vec![Arc::new(Fake("a")), Arc::new(Fake("b"))];
        assert_eq!(find(&sources, "b").map(|s| s.kind()), Some("b"));
        assert!(find(&sources, "c").is_none());
    }

    /// A source whose action answers with a JSON value.
    struct Answering;

    impl Source for Answering {
        fn kind(&self) -> &'static str {
            "answering"
        }
        fn run(self: Arc<Self>, _publisher: Publisher) {}
        fn action(
            &self,
            _tile: InstanceId,
            _name: &str,
            _payload: serde_json::Value,
        ) -> Result<serde_json::Value, String> {
            Ok(serde_json::json!({"a": 1}))
        }
    }

    #[test]
    fn an_action_returns_the_sources_answer() {
        let result = Answering.action(InstanceId(1), "ping", serde_json::json!({}));
        assert_eq!(result, Ok(serde_json::json!({"a": 1})));
    }

    #[test]
    fn the_default_action_is_refused() {
        let source = Fake("a");
        let result = source.action(InstanceId(1), "ping", serde_json::json!({}));
        assert_eq!(result, Err("no actions".to_string()));
    }

    #[test]
    fn the_default_bar_action_is_refused() {
        let result = Fake("a").bar_action("ping", serde_json::json!({}));
        assert_eq!(result, Err("no bar actions".to_string()));
    }

    /// The kinds named by the manifests under `packages/widgets/src`, found by
    /// scanning each `manifest.ts` for its `kind: "…"` line.
    fn manifest_kinds() -> Vec<String> {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packages/widgets/src");
        let mut kinds = Vec::new();
        for entry in std::fs::read_dir(&dir).expect("packages/widgets/src") {
            let path = entry.expect("entry").path().join("manifest.ts");
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            for line in text.lines() {
                let Some(rest) = line.trim().strip_prefix("kind: \"") else {
                    continue;
                };
                kinds.push(rest.split('"').next().expect("closing quote").to_string());
            }
        }
        kinds
    }

    #[test]
    fn the_built_in_kinds_are_those_of_the_manifests() {
        let mut manifests = manifest_kinds();
        manifests.sort();
        assert_eq!(manifests, berth_core::external::BUILT_IN_KINDS);
    }

    #[test]
    fn every_source_kind_is_a_valid_unique_kind_with_a_manifest() {
        let manifests = manifest_kinds();
        assert!(manifests.len() >= 5, "found manifests: {manifests:?}");
        let mut seen = std::collections::HashSet::new();
        for source in all() {
            let kind = source.kind();
            assert!(
                berth_core::layout::WidgetKind::parse(kind).is_some(),
                "{kind} is not a widget kind"
            );
            assert!(seen.insert(kind), "two sources share the kind {kind}");
            assert!(
                manifests.iter().any(|m| m == kind),
                "no manifest declares kind {kind}"
            );
        }
    }
}
