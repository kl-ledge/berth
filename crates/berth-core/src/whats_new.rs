//! The « Quoi de neuf » decision: which release notes the window shows.
//!
//! Pure logic over version strings and the list of notes files that ship with
//! the app. The app crate reads the files and the settings, calls into here,
//! and opens the window only when a view comes back.

use std::cmp::Ordering;
use std::fmt;

use serde::Serialize;

/// A `major.minor.patch` version with an optional `-pre` suffix.
///
/// A final version sorts above its own pre-releases; pre-releases of the same
/// triple compare as semver does ([`pre_cmp`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Option<String>,
}

impl Version {
    /// Reads `x.y.z` or `x.y.z-pre`. Anything else (`0.18`, `v0.18.0`, `dev`)
    /// is `None`.
    pub fn parse(text: &str) -> Option<Version> {
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) if !pre.is_empty() => (core, Some(pre.to_string())),
            Some(_) => return None,
            None => (text, None),
        };
        let mut parts = core.split('.');
        let major = number(parts.next()?)?;
        let minor = number(parts.next()?)?;
        let patch = number(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some(Version {
            major,
            minor,
            patch,
            pre,
        })
    }
}

/// A plain decimal number without sign or leading zero, so `Display` gives
/// back exactly what was parsed.
fn number(part: &str) -> Option<u64> {
    let plain = !part.is_empty()
        && part.bytes().all(|b| b.is_ascii_digit())
        && (part == "0" || !part.starts_with('0'));
    if plain {
        part.parse().ok()
    } else {
        None
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => pre_cmp(a, b),
            })
    }
}

/// Orders two pre-release suffixes as semver does: identifier by identifier
/// (split on `.`), numeric ones by value, a numeric one below an alphanumeric
/// one, others as text; when one is a prefix of the other, the shorter is
/// lower. `rc.9` < `rc.10`, `alpha` < `alpha.1`, `1` < `alpha`.
fn pre_cmp(a: &str, b: &str) -> Ordering {
    let mut left = a.split('.');
    let mut right = b.split('.');
    loop {
        let order = match (left.next(), right.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => match (number(x), number(y)) {
                (Some(m), Some(n)) => m.cmp(&n),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => x.cmp(y),
            },
        };
        if order != Ordering::Equal {
            return order;
        }
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

/// One notes file that ships with the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// The version the notes are for, as written in the file name.
    pub version: String,
    /// Whether the matching `.webm` is embedded.
    pub video: bool,
}

/// What the window shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatsNewView {
    /// The installed version.
    pub installed: String,
    /// The versions whose notes are shown, newest first.
    pub versions: Vec<String>,
    /// The version whose video plays, when one of the shown versions has it.
    pub video: Option<String>,
}

/// Releases with a readable version, newest first.
fn readable(releases: &[Release]) -> Vec<(Version, &Release)> {
    let mut list: Vec<(Version, &Release)> = releases
        .iter()
        .filter_map(|r| Version::parse(&r.version).map(|v| (v, r)))
        .collect();
    list.sort_by(|a, b| b.0.cmp(&a.0));
    list
}

/// Builds the view from the chosen releases, newest first.
fn view(installed: &Version, chosen: Vec<(Version, &Release)>) -> Option<WhatsNewView> {
    if chosen.is_empty() {
        return None;
    }
    let video = chosen
        .iter()
        .find(|(_, r)| r.video)
        .map(|(v, _)| v.to_string());
    Some(WhatsNewView {
        installed: installed.to_string(),
        versions: chosen.iter().map(|(v, _)| v.to_string()).collect(),
        video,
    })
}

/// The window at the first start after an update.
///
/// With a readable `last_seen`, every release in `(last_seen, installed]`;
/// without one, only the newest release at or below `installed`. `None` when
/// nothing qualifies (same version, rollback, no notes, unreadable
/// `installed`).
pub fn at_start(
    installed: &str,
    last_seen: Option<&str>,
    releases: &[Release],
) -> Option<WhatsNewView> {
    let installed = Version::parse(installed)?;
    let below = readable(releases)
        .into_iter()
        .filter(|(v, _)| *v <= installed);
    let chosen: Vec<_> = match last_seen.and_then(Version::parse) {
        Some(seen) => below.filter(|(v, _)| *v > seen).collect(),
        None => below.take(1).collect(),
    };
    view(&installed, chosen)
}

/// The window opened by hand: the newest release at or below `installed`,
/// alone.
pub fn on_demand(installed: &str, releases: &[Release]) -> Option<WhatsNewView> {
    let installed = Version::parse(installed)?;
    let chosen = readable(releases)
        .into_iter()
        .filter(|(v, _)| *v <= installed)
        .take(1)
        .collect();
    view(&installed, chosen)
}

/// The version to store as seen: the higher of the two readable versions, so
/// a rollback never lowers it. `installed` when `last_seen` is `None` or
/// unreadable.
pub fn seen(last_seen: Option<&str>, installed: &str) -> String {
    match (
        last_seen.and_then(Version::parse),
        Version::parse(installed),
    ) {
        (Some(old), Some(new)) if old > new => old.to_string(),
        _ => installed.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(v: &str, video: bool) -> Release {
        Release {
            version: v.to_string(),
            video,
        }
    }

    #[test]
    fn versions_order_with_prereleases_below_finals() {
        assert!(Version::parse("0.18.0-rc.1").unwrap() < Version::parse("0.18.0").unwrap());
        assert!(Version::parse("0.9.9").unwrap() < Version::parse("0.10.0").unwrap());
        assert_eq!(Version::parse("0.18"), None);
        assert_eq!(Version::parse("v0.18.0"), None);
    }

    #[test]
    fn prereleases_order_like_semver() {
        let v = |text: &str| Version::parse(text).unwrap();
        assert!(v("1.0.0-rc.9") < v("1.0.0-rc.10"));
        assert!(v("1.0.0-alpha") < v("1.0.0-alpha.1"));
        assert!(v("1.0.0-1") < v("1.0.0-alpha"));
        assert!(v("1.0.0-alpha.beta") < v("1.0.0-beta"));
        assert!(v("1.0.0-rc.10") < v("1.0.0"));
        assert_eq!(v("1.0.0-rc.1").cmp(&v("1.0.0-rc.1")), Ordering::Equal);
        assert_ne!(v("1.0.0-rc.01").cmp(&v("1.0.0-rc.1")), Ordering::Equal);
    }

    #[test]
    fn display_gives_the_original_form() {
        assert_eq!(
            Version::parse("0.18.0-rc.1").unwrap().to_string(),
            "0.18.0-rc.1"
        );
        assert_eq!(Version::parse("1.20.3").unwrap().to_string(), "1.20.3");
    }

    #[test]
    fn first_start_after_a_feature_release_shows_its_notes_and_video() {
        let v = at_start(
            "0.18.0",
            Some("0.17.3"),
            &[r("0.17.0", false), r("0.18.0", true)],
        )
        .unwrap();
        assert_eq!(
            (v.installed.as_str(), v.versions.clone(), v.video.as_deref()),
            ("0.18.0", vec!["0.18.0".to_string()], Some("0.18.0"))
        );
    }

    #[test]
    fn every_version_of_the_interval_is_listed_newest_first() {
        let v = at_start(
            "0.19.1",
            Some("0.17.3"),
            &[r("0.17.0", false), r("0.18.0", false), r("0.19.0", true)],
        )
        .unwrap();
        assert_eq!(v.versions, ["0.19.0", "0.18.0"]);
    }

    #[test]
    fn video_only_when_its_version_is_in_the_interval() {
        let v = at_start(
            "0.19.1",
            Some("0.18.5"),
            &[r("0.18.0", false), r("0.19.0", false), r("0.17.0", true)],
        )
        .unwrap();
        assert_eq!(
            (v.versions.clone(), v.video),
            (vec!["0.19.0".to_string()], None)
        );
    }

    #[test]
    fn nothing_when_the_interval_has_no_notes() {
        assert_eq!(
            at_start("0.17.3", Some("0.17.2"), &[r("0.17.0", true)]),
            None
        );
    }

    #[test]
    fn rollback_shows_nothing() {
        assert_eq!(
            at_start("0.17.0", Some("0.18.0"), &[r("0.17.0", true)]),
            None
        );
    }

    #[test]
    fn same_version_shows_nothing() {
        assert_eq!(
            at_start("0.18.0", Some("0.18.0"), &[r("0.18.0", true)]),
            None
        );
    }

    #[test]
    fn missing_last_seen_shows_newest_notes_at_or_below_installed() {
        let v = at_start(
            "0.18.1",
            None,
            &[r("0.17.0", false), r("0.18.0", true), r("0.19.0", false)],
        )
        .unwrap();
        assert_eq!(
            (v.versions.clone(), v.video.as_deref()),
            (vec!["0.18.0".to_string()], Some("0.18.0"))
        );
    }

    #[test]
    fn unreadable_last_seen_counts_as_missing() {
        assert_eq!(
            at_start("0.18.0", Some("bogus"), &[r("0.18.0", true)])
                .unwrap()
                .versions,
            ["0.18.0"]
        );
    }

    #[test]
    fn unreadable_installed_shows_nothing() {
        assert_eq!(at_start("dev", Some("0.17.0"), &[r("0.18.0", true)]), None);
    }

    #[test]
    fn unreadable_releases_are_ignored() {
        let v = at_start("0.18.0", None, &[r("notes", true), r("0.18.0", false)]).unwrap();
        assert_eq!(v.versions, ["0.18.0"]);
    }

    #[test]
    fn on_demand_prefers_installed_then_newest_below() {
        assert_eq!(
            on_demand("0.18.0", &[r("0.17.0", false), r("0.18.0", true)])
                .unwrap()
                .versions,
            ["0.18.0"]
        );
        assert_eq!(
            on_demand(
                "0.18.2",
                &[r("0.17.0", false), r("0.18.0", true), r("0.19.0", false)]
            )
            .unwrap()
            .versions,
            ["0.18.0"]
        );
        assert_eq!(on_demand("0.16.0", &[r("0.17.0", true)]), None);
    }

    #[test]
    fn seen_never_goes_down() {
        assert_eq!(seen(Some("0.18.0"), "0.17.0"), "0.18.0");
        assert_eq!(seen(Some("0.17.0"), "0.18.0"), "0.18.0");
        assert_eq!(seen(None, "0.18.0"), "0.18.0");
        assert_eq!(seen(Some("bogus"), "0.18.0"), "0.18.0");
    }
}
