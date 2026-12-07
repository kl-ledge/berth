//! Builds the grouped results of a query and resolves a result key to an action.
//!
//! It combines already-found applications and files with settings pages, the
//! calculator and the web fallback; it never lists applications or files itself.

use std::cmp::Reverse;

use super::pages::NORMALIZED_PAGES;
use super::query::clip;
use super::{
    evaluate, format_number, match_normalized, normalize, web_url, AppEntry, FileEntry, Group, Hit,
    Kind, Match, Results, Search, Target, Usage, SETTINGS_PAGES,
};

const EMPTY_QUERY_APPS: usize = 6;
const MAX_APPS: usize = 5;
const MAX_SETTINGS: usize = 4;
/// Files shown at most; the caller asks the index for no more.
pub const MAX_FILES: usize = 5;
const MAX_ROWS: usize = 14;
const SETTINGS_SUBTITLE: &str = "Réglages";

/// A scored candidate; the derived order is the ranking (best first).
type Rank = (Match, Reverse<u32>);

impl Search {
    /// Creates a search with the given opening counters and no applications.
    pub fn new(usage: Usage) -> Search {
        Search {
            apps: Vec::new(),
            names: Vec::new(),
            usage,
            last_files: Vec::new(),
        }
    }

    /// Replaces the application list, dropping uninstallers, and normalizes the names once.
    pub fn set_apps(&mut self, apps: Vec<AppEntry>) {
        (self.apps, self.names) = apps
            .into_iter()
            .map(|a| {
                let name = normalize(&a.name);
                (a, name)
            })
            .filter(|(_, name)| {
                !(name.starts_with("desinstaller") || name.starts_with("uninstall"))
            })
            .unzip();
    }

    /// Returns the applications searched.
    pub fn apps(&self) -> &[AppEntry] {
        &self.apps
    }

    /// Answers `text` without files.
    pub fn query(&self, query_id: u64, text: &str) -> Results {
        self.assemble(query_id, text, &[])
    }

    /// Answers `text` with `files`, which become the only files that can be opened.
    pub fn with_files(&mut self, query_id: u64, text: &str, files: Vec<FileEntry>) -> Results {
        let results = self.assemble(query_id, text, &files);
        let shown: Vec<&str> = results
            .groups
            .iter()
            .filter(|g| g.kind == Kind::File)
            .flat_map(|g| g.hits.iter())
            .filter_map(|h| h.key.strip_prefix("file:"))
            .collect();
        self.last_files = files
            .iter()
            .filter(|f| shown.contains(&f.path.as_str()))
            .cloned()
            .collect();
        results
    }

    /// Resolves a result key to an action.
    ///
    /// Returns `None` for an unknown key, an application or settings page that
    /// was not offered, or a file that was not in the last answer: the view
    /// sends keys back, so they are never trusted.
    pub fn target(&self, key: &str, reveal: bool) -> Option<Target> {
        let (prefix, rest) = key.split_once(':')?;
        match prefix {
            "app" => self
                .apps
                .iter()
                .any(|a| a.id == rest)
                .then(|| Target::App(rest.to_owned())),
            "setting" => SETTINGS_PAGES
                .iter()
                .any(|p| p.uri == rest)
                .then(|| Target::Uri(rest.to_owned())),
            "file" => self.last_files.iter().any(|f| f.path == rest).then(|| {
                if reveal {
                    Target::Reveal(rest.to_owned())
                } else {
                    Target::File(rest.to_owned())
                }
            }),
            "calc" => evaluate(rest).map(|v| Target::Copy(format_number(v))),
            "web" => Some(Target::Uri(web_url(rest))),
            _ => None,
        }
    }

    /// Counts an opening of an application or settings page; returns whether it was
    /// counted, so that the caller saves the counters only when they changed.
    pub fn opened(&mut self, key: &str) -> bool {
        let countable = key.starts_with("app:") || key.starts_with("setting:");
        let counted = countable && self.target(key, false).is_some();
        if counted {
            self.usage.record(key);
        }
        counted
    }

    /// Returns the opening counters, for persistence.
    pub fn usage(&self) -> &Usage {
        &self.usage
    }

    fn assemble(&self, query_id: u64, text: &str, files: &[FileEntry]) -> Results {
        let typed = clip(text);
        let query = normalize(&typed);
        if query.is_empty() {
            return self.suggestions(query_id);
        }

        let mut apps = self.ranked_apps(&query);
        let mut settings = self.ranked_settings(&query);
        let calc = evaluate(&typed).map(|v| calc_hit(&query, &typed, v));

        // Without a calculation, the better head of the two lists is the best result; an
        // application wins a tie.
        let best = match (apps.first(), settings.first()) {
            (Some(a), Some(s)) if s.0 < a.0 => &mut settings,
            (Some(_), _) => &mut apps,
            _ => &mut settings,
        };
        let top = calc.or_else(|| (!best.is_empty()).then(|| best.remove(0).1));

        let mut groups = vec![
            group(Kind::App, apps.into_iter().map(|r| r.1).collect(), MAX_APPS),
            group(
                Kind::Setting,
                settings.into_iter().map(|r| r.1).collect(),
                MAX_SETTINGS,
            ),
            group(Kind::File, files.iter().map(file_hit).collect(), MAX_FILES),
            group(Kind::Web, vec![web_hit(&typed)], 1),
        ];
        enforce_total(&mut groups, top.is_some());
        groups.retain(|g| !g.hits.is_empty());
        Results {
            query_id,
            top,
            groups,
        }
    }

    fn suggestions(&self, query_id: u64) -> Results {
        // Every application matches the empty query alike: the counters, then the name,
        // order them.
        let all = self
            .apps
            .iter()
            .zip(&self.names)
            .map(|(a, name)| (Match::Exact, app_hit(a), name.as_str()));
        let hits = self.sorted(all).into_iter().map(|(_, hit)| hit).collect();
        Results {
            query_id,
            top: None,
            groups: vec![group(Kind::App, hits, EMPTY_QUERY_APPS)]
                .into_iter()
                .filter(|g| !g.hits.is_empty())
                .collect(),
        }
    }

    fn ranked_apps(&self, query: &str) -> Vec<(Rank, Hit)> {
        let scored = self.apps.iter().zip(&self.names).filter_map(|(a, name)| {
            let m = match_normalized(query, name, &[])?;
            Some((m, app_hit(a), name.as_str()))
        });
        self.sorted(scored)
    }

    fn ranked_settings(&self, query: &str) -> Vec<(Rank, Hit)> {
        // Ties keep the table's order, most common page first, not the alphabet.
        let pages = SETTINGS_PAGES.iter().zip(NORMALIZED_PAGES.iter());
        let scored = pages.enumerate().filter_map(|(index, (p, normalized))| {
            let m = match_normalized(query, &normalized.title, &normalized.keywords)?;
            let hit = Hit {
                key: format!("setting:{}", p.uri),
                kind: Kind::Setting,
                title: p.title.to_owned(),
                subtitle: Some(SETTINGS_SUBTITLE.to_owned()),
                icon_id: None,
            };
            Some((m, hit, index))
        });
        self.sorted(scored)
    }

    /// Sorts by rank, then by `tie`: the normalized title for applications, the table
    /// position for settings pages.
    fn sorted<T: Ord>(&self, scored: impl Iterator<Item = (Match, Hit, T)>) -> Vec<(Rank, Hit)> {
        let mut all: Vec<(Rank, T, Hit)> = scored
            .map(|(m, hit, tie)| ((m, Reverse(self.usage.count(&hit.key))), tie, hit))
            .collect();
        all.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
        all.into_iter().map(|(rank, _, hit)| (rank, hit)).collect()
    }
}

/// Trims the lowest-priority groups until the panel fits `MAX_ROWS`; web is never trimmed.
fn enforce_total(groups: &mut [Group], has_top: bool) {
    let mut total = usize::from(has_top) + groups.iter().map(|g| g.hits.len()).sum::<usize>();
    for kind in [Kind::File, Kind::Setting, Kind::App] {
        if let Some(g) = groups.iter_mut().find(|g| g.kind == kind) {
            while total > MAX_ROWS && g.hits.pop().is_some() {
                total -= 1;
            }
        }
    }
}

fn group(kind: Kind, mut hits: Vec<Hit>, cap: usize) -> Group {
    hits.truncate(cap);
    Group { kind, hits }
}

fn app_hit(a: &AppEntry) -> Hit {
    Hit {
        key: format!("app:{}", a.id),
        kind: Kind::App,
        title: a.name.clone(),
        subtitle: None,
        icon_id: a.icon_id.clone(),
    }
}

fn file_hit(f: &FileEntry) -> Hit {
    Hit {
        key: format!("file:{}", f.path),
        kind: Kind::File,
        title: f.name.clone(),
        subtitle: Some(f.folder.clone()),
        icon_id: None,
    }
}

fn calc_hit(query: &str, typed: &str, value: f64) -> Hit {
    Hit {
        key: format!("calc:{query}"),
        kind: Kind::Calc,
        title: format!("= {}", format_number(value)),
        subtitle: Some(typed.trim().to_owned()),
        icon_id: None,
    }
}

fn web_hit(typed: &str) -> Hit {
    let text = typed.trim();
    Hit {
        key: format!("web:{text}"),
        kind: Kind::Web,
        title: format!("Rechercher « {text} » sur le web"),
        subtitle: None,
        icon_id: None,
    }
}
