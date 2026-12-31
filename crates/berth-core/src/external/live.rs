//! What a program gives the settings page of its widget: the lists of its choices, and its
//! lines of information. Nothing of it is stored.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use super::text::{cleaned, is_shown};
use super::{ChoiceOption, Manifest, SettingKind, Tone};

/// Most options of a list.
const MAX_OPTIONS: usize = 100;

/// Most lists, and most lines, that the settings of a widget may name.
pub(super) const MAX_NAMES: usize = 20;

/// Longest value or label of an option, and longest line, in characters.
pub(super) const MAX_CHARS: usize = 200;

/// A line of information.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfoLine {
    /// The text.
    pub text: String,
    /// Its colour.
    #[serde(default)]
    pub tone: Tone,
}

/// Like all that a program says, never logged.
impl fmt::Debug for InfoLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({} bytes)", self.text.len())
    }
}

/// The names under which the settings of a widget wait for something from its program.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    /// The lists: `optionsFrom` of a choice.
    pub options: BTreeSet<String>,
    /// The lines: `from` of an `info`.
    pub info: BTreeSet<String>,
    /// The settings that are a secret or an account.
    pub secrets: BTreeSet<String>,
    /// Those that are an account, whose secret the program may replace.
    pub accounts: BTreeSet<String>,
}

impl Names {
    /// Those that `manifest` declares.
    pub fn of(manifest: &Manifest) -> Self {
        let mut names = Self::default();
        for spec in &manifest.settings {
            if spec.is_secret() {
                names.secrets.insert(spec.id.clone());
            }
            match &spec.kind {
                SettingKind::Choice {
                    options_from: Some(name),
                    ..
                } => names.options.insert(name.clone()),
                SettingKind::Info { from } => names.info.insert(from.clone()),
                SettingKind::Account { .. } => names.accounts.insert(spec.id.clone()),
                _ => false,
            };
        }
        names
    }
}

/// What the settings page shows of it, by name.
#[derive(Clone, Default, PartialEq, Eq, Serialize)]
pub struct LiveView {
    /// The lists. One that is not there did not come yet.
    pub options: BTreeMap<String, Vec<ChoiceOption>>,
    /// The lines.
    pub info: BTreeMap<String, InfoLine>,
    /// The name of each account signed in to, by its setting. Berth's own: the program does
    /// not give it here.
    pub accounts: BTreeMap<String, String>,
}

impl fmt::Debug for LiveView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (options, info) = (self.options.len(), self.info.len());
        write!(f, "({options} lists, {info} lines)")
    }
}

/// What the program under way gave last. Only the names its widget declares are kept, so it
/// cannot grow without end.
#[derive(Debug, Default)]
pub struct Live {
    names: Names,
    view: LiveView,
    changed: bool,
}

impl Live {
    /// Says which names the widget declares now.
    pub fn know(&mut self, names: Names) {
        if names == self.names {
            return;
        }
        let (options, info) = (self.view.options.len(), self.view.info.len());
        self.view.options.retain(|n, _| names.options.contains(n));
        self.view.info.retain(|n, _| names.info.contains(n));
        self.changed |= (options, info) != (self.view.options.len(), self.view.info.len());
        self.names = names;
    }

    /// Takes the lists that the program sent; those it did not send stay. Returns the names of
    /// those refused, whose former list stays too: too long, with a value twice, or a text
    /// that is blank, too long or hides something.
    pub fn options(&mut self, sent: BTreeMap<String, Vec<ChoiceOption>>) -> Vec<String> {
        let mut refused = Vec::new();
        for (name, list) in sent {
            if !self.names.options.contains(&name) {
                continue;
            }
            if !is_good(&list) {
                refused.push(name);
            } else if self.view.options.get(&name) != Some(&list) {
                self.view.options.insert(name, list);
                self.changed = true;
            }
        }
        refused
    }

    /// Takes the lines that the program sent; those it did not send stay, and a blank one
    /// removes the former. One that is too long is cut, and hidden characters are left out.
    pub fn info(&mut self, sent: BTreeMap<String, InfoLine>) {
        for (name, mut line) in sent {
            if !self.names.info.contains(&name) {
                continue;
            }
            line.text = cleaned(&line.text);
            if !is_shown(&line.text) {
                self.changed |= self.view.info.remove(&name).is_some();
                continue;
            }
            if let Some((end, _)) = line.text.char_indices().nth(MAX_CHARS) {
                line.text.truncate(end);
            }
            if self.view.info.get(&name) != Some(&line) {
                self.view.info.insert(name, line);
                self.changed = true;
            }
        }
    }

    /// Whether something changed since [`Live::changed`] was last asked.
    pub fn waits(&self) -> bool {
        self.changed
    }

    /// What to show now, when it changed since this was last asked.
    pub fn changed(&mut self) -> Option<LiveView> {
        std::mem::take(&mut self.changed).then(|| self.view.clone())
    }

    /// Whether `setting` is one of the widget's accounts.
    pub fn is_account(&self, setting: &str) -> bool {
        self.names.accounts.contains(setting)
    }

    /// Forgets all but the names: its program is gone. Returns whether the settings may still
    /// show something, a line whose removal was not said yet included.
    pub fn forget(&mut self) -> bool {
        let pending = std::mem::take(&mut self.changed);
        std::mem::take(&mut self.view) != LiveView::default() || pending
    }
}

fn is_good(list: &[ChoiceOption]) -> bool {
    let mut seen = HashSet::new();
    let fits = |text: &str| is_shown(text) && text.chars().count() <= MAX_CHARS;
    list.len() <= MAX_OPTIONS
        && list
            .iter()
            .all(|o| fits(&o.value) && fits(&o.label) && seen.insert(o.value.as_str()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn option(value: &str) -> ChoiceOption {
        ChoiceOption {
            value: value.into(),
            label: value.to_uppercase(),
        }
    }

    fn list(values: &[&str]) -> Vec<ChoiceOption> {
        values.iter().map(|value| option(value)).collect()
    }

    fn info(text: &str) -> InfoLine {
        InfoLine {
            text: text.into(),
            tone: Tone::Normal,
        }
    }

    /// A widget with the lists « cars » and « trips », and the line « last ».
    fn live() -> Live {
        let mut live = Live::default();
        live.know(Names {
            options: ["cars", "trips"].map(str::to_owned).into(),
            info: ["last"].map(str::to_owned).into(),
            ..Names::default()
        });
        live
    }

    fn lists(all: &[(&str, Vec<ChoiceOption>)]) -> BTreeMap<String, Vec<ChoiceOption>> {
        all.iter().map(|(n, l)| ((*n).into(), l.clone())).collect()
    }

    fn lines(all: &[(&str, &str)]) -> BTreeMap<String, InfoLine> {
        all.iter().map(|(n, t)| ((*n).into(), info(t))).collect()
    }

    #[test]
    fn a_list_replaces_the_former_one_of_its_name_alone() {
        let mut live = live();
        assert_eq!(live.changed(), None);
        assert!(live
            .options(lists(&[("cars", list(&["a"])), ("trips", list(&["t"]))]))
            .is_empty());
        assert!(live
            .options(lists(&[("cars", list(&["b", "c"]))]))
            .is_empty());
        let view = live.changed().unwrap();
        assert_eq!(
            view.options,
            lists(&[("cars", list(&["b", "c"])), ("trips", list(&["t"]))])
        );
        assert_eq!(live.changed(), None, "said once");
        live.options(lists(&[("cars", list(&["b", "c"]))]));
        assert!(!live.waits(), "nothing new");
        live.options(lists(&[("cars", Vec::new())]));
        assert_eq!(
            live.changed().unwrap().options["cars"],
            [],
            "an empty list is one"
        );
    }

    #[test]
    fn a_list_nobody_asked_for_is_dropped() {
        let mut live = live();
        assert!(live
            .options(lists(&[("planes", list(&["a"])), ("last", list(&["a"]))]))
            .is_empty());
        live.info(lines(&[("cars", "a"), ("else", "b")]));
        assert_eq!(live.changed(), None);
    }

    #[test]
    fn a_wrong_list_leaves_the_former_and_is_named() {
        let mut live = live();
        live.options(lists(&[("cars", list(&["a"]))]));
        live.changed();
        let numbered = |count: usize| (0..count).map(|n| option(&format!("v{n}"))).collect();
        let long = "é".repeat(201);
        let blank = ChoiceOption {
            value: "a".into(),
            label: " ".into(),
        };
        for bad in [
            numbered(101),
            list(&["a", "a"]),
            list(&[""]),
            list(&[&long]),
            vec![blank],
        ] {
            assert_eq!(live.options(lists(&[("cars", bad)])), ["cars"]);
            assert!(!live.waits());
        }
        assert!(live.options(lists(&[("cars", numbered(100))])).is_empty());
        assert_eq!(live.changed().unwrap().options["cars"].len(), 100);
    }

    #[test]
    fn a_line_is_shown_until_another_or_a_blank_one() {
        let mut live = live();
        live.info(lines(&[("last", "il y a 2 min")]));
        assert_eq!(
            live.changed().unwrap().info,
            lines(&[("last", "il y a 2 min")])
        );
        live.info(lines(&[("last", &"é".repeat(300))]));
        assert_eq!(
            live.changed().unwrap().info["last"].text,
            "é".repeat(200),
            "cut"
        );
        live.info(lines(&[("last", " ")]));
        assert!(live.changed().unwrap().info.is_empty());
    }

    #[test]
    fn all_is_forgotten_at_once() {
        let mut live = live();
        assert!(!live.forget(), "there was nothing");
        live.options(lists(&[("cars", list(&["a"]))]));
        live.changed();
        assert!(live.forget());
        assert!(!live.waits());
        live.options(lists(&[("cars", list(&["a"]))]));
        assert!(live.waits(), "the names stay");
    }

    #[test]
    fn what_is_no_longer_declared_leaves() {
        let mut live = live();
        live.options(lists(&[("cars", list(&["a"])), ("trips", list(&["t"]))]));
        live.changed();
        live.know(Names {
            options: ["trips".to_owned()].into(),
            ..Names::default()
        });
        assert_eq!(
            live.changed().unwrap().options,
            lists(&[("trips", list(&["t"]))])
        );
    }

    #[test]
    fn it_is_written_as_the_settings_read_it_and_never_logged() {
        let mut live = live();
        live.options(lists(&[("cars", list(&["s3cret"]))]));
        live.info(lines(&[("last", "s3cret")]));
        let view = live.changed().unwrap();
        assert_eq!(
            serde_json::to_value(&view).unwrap(),
            json!({
                "options": { "cars": [{ "value": "s3cret", "label": "S3CRET" }] },
                "info": { "last": { "text": "s3cret", "tone": "normal" } },
                "accounts": {}
            })
        );
        assert!(!format!("{view:?}{live:?}").contains("s3cret"));
    }

    #[test]
    fn what_the_settings_still_show_is_forgotten_too() {
        let mut live = live();
        live.info(lines(&[("last", "a")]));
        live.changed();
        live.info(lines(&[("last", " ")]));
        assert!(live.forget(), "the removal was not said yet");
        assert!(!live.forget());
    }

    #[test]
    fn a_text_that_hides_something_is_not_shown_as_it_is() {
        let mut live = live();
        for bad in ["a\u{202e}b", "a\u{200b}", "\u{3164}", "a\nb"] {
            assert_eq!(live.options(lists(&[("cars", list(&[bad]))])), ["cars"]);
        }
        live.info(lines(&[("last", "Lu\u{202e} à\n10:30\u{200b}")]));
        let shown = live.changed().unwrap();
        assert_eq!(shown.info["last"].text, "Lu à 10:30");
        live.info(lines(&[("last", "\u{3164}\u{200b}")]));
        assert!(
            live.changed().unwrap().info.is_empty(),
            "nothing is left of it"
        );
    }
}
