//! Installed widgets: what the app found in their folders, their setting values
//! and how the snapshot lists them.
//!
//! None of these intents touches the layout lock: it guards tiles only.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::external::life::State;
use crate::external::live::Names;
use crate::external::{
    accept, built_in_sizes, effective, given, hidden, Access, Agreement, Manifest, Values,
};
use crate::layout::{Allowed, InstanceId, MonitorId, Size, WidgetKind};
use crate::search::normalize;
use crate::snapshot::{ExternalView, SizeRange};

use super::{Core, Refusal};

/// One folder of the widgets directory, as the app read it.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// The folder's name, which is the widget's id when the manifest is good.
    pub folder: String,
    /// The checked manifest, or the French line saying why there is none.
    pub manifest: Result<Manifest, String>,
    /// Changes when the folder's files do, so a view reloads.
    pub revision: u32,
}

/// What the app needs to know to run the program of an installed widget.
#[derive(Debug, Clone, PartialEq)]
pub struct ExternalProgram {
    /// The widget.
    pub kind: WidgetKind,
    /// What it asks for.
    pub access: Access,
    /// Whether the person agreed to all of it.
    pub allowed: bool,
    /// Whether one of its tiles is on a screen, or it has a line in the bar.
    pub placed: bool,
    /// Changes when the folder's files do.
    pub revision: u32,
    /// The values of its settings, as [`Core::given_values`] gives them.
    pub values: Values,
    /// The lists and lines its settings wait for.
    pub names: Names,
}

/// The version of a widget that was allowed until it was asked about again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stood(Option<String>);

impl Core {
    /// Replaces the installed widgets and returns whether the list changed. Stored
    /// values and tiles stay, even for a widget that left or no longer parses.
    pub fn set_external(&mut self, mut found: Vec<Found>) -> bool {
        found.sort_by_cached_key(order);
        let changed = found != self.external;
        let former = std::mem::replace(&mut self.external, found);
        self.forget_former_lines(&former);
        changed
    }

    /// Stores one setting's value for an installed widget. `null` is no place, kept as such even
    /// when the default is the weather's; for a value of the program's list, it takes the
    /// choice back.
    ///
    /// # Errors
    ///
    /// [`Refusal::BadKind`] when no installed widget with a good manifest has this id,
    /// [`Refusal::BadValue`] for a setting it does not declare or a value it does not
    /// accept.
    pub fn set_external_value(
        &mut self,
        kind: &WidgetKind,
        setting: &str,
        value: Value,
    ) -> Result<(), Refusal> {
        let manifest = self.manifest(kind).ok_or(Refusal::BadKind)?;
        let spec = manifest.settings.iter().find(|spec| spec.id == setting);
        let spec = spec.ok_or(Refusal::BadValue)?;
        if spec.is_secret() {
            return Err(Refusal::BadValue);
        }
        if value.is_null() && spec.is_from_program() {
            if let Some(stored) = self.settings.external.get_mut(kind.as_str()) {
                stored.remove(setting);
            }
            return Ok(());
        }
        if !accept(spec, &value) {
            return Err(Refusal::BadValue);
        }
        self.settings
            .external
            .entry(kind.as_str().to_owned())
            .or_default()
            .insert(setting.to_owned(), value);
        Ok(())
    }

    /// Drops the values stored for what is now a secret or an account: a key that an earlier
    /// version of the widget had as a text. Returns whether there were some.
    pub fn drop_former_texts(&mut self) -> bool {
        let mut dropped = false;
        for found in &self.external {
            let Ok(manifest) = &found.manifest else {
                continue;
            };
            let Some(stored) = self.settings.external.get_mut(&found.folder) else {
                continue;
            };
            for spec in manifest.settings.iter().filter(|spec| spec.is_secret()) {
                dropped |= stored.remove(&spec.id).is_some();
            }
        }
        dropped
    }

    /// Drops the values stored for a widget and its agreement; its tiles stay.
    pub fn forget_external(&mut self, kind: &WidgetKind) {
        self.settings.external.remove(kind.as_str());
        self.forbid_external(kind);
    }

    /// Records that the person allowed a widget what they were shown, `seen`.
    ///
    /// # Errors
    ///
    /// [`Refusal::BadKind`] when no installed widget with a good manifest has this id,
    /// [`Refusal::BadValue`] when `seen` is not what it asks now: its folder changed while
    /// the question was open.
    pub fn allow_external(&mut self, kind: &WidgetKind, seen: &Access) -> Result<(), Refusal> {
        let manifest = self.manifest(kind).ok_or(Refusal::BadKind)?;
        let wanted = Access::of(manifest).filter(|wanted| wanted == seen);
        let access = wanted.ok_or(Refusal::BadValue)?;
        let agreement = Agreement {
            access,
            confirmed: true,
        };
        self.settings
            .external_access
            .insert(kind.as_str().to_owned(), agreement);
        self.follow_bar_views();
        Ok(())
    }

    /// Has the person asked again before a program of `kind` runs, whatever its version: the
    /// widget was installed anew. Its agreement is not withdrawn: what it was given stays.
    /// Returns what [`Core::undo_asking`] needs, if the widget was allowed until then.
    pub fn ask_external_again(&mut self, kind: &WidgetKind) -> Option<Stood> {
        let confirmed = |given: &Agreement| given.confirmed;
        let given = self.settings.external_access.get(kind.as_str());
        let stood = given.is_some_and(confirmed) && self.is_allowed(kind);
        let version = self.manifest(kind).map(|manifest| manifest.version.clone());
        let stood = version.filter(|_| stood).map(Stood);
        if let Some(agreement) = self.settings.external_access.get_mut(kind.as_str()) {
            agreement.confirmed = false;
        }
        self.follow_bar_views();
        stood
    }

    /// The widget was not installed anew after all: it is allowed again as it was, when its
    /// `folder` is back in the version that was. An agreement withdrawn meanwhile stays so.
    pub fn undo_asking(&mut self, kind: &WidgetKind, stood: &Stood, folder: Option<&Manifest>) {
        if folder.is_none_or(|folder| folder.version != stood.0) {
            return;
        }
        if let Some(agreement) = self.settings.external_access.get_mut(kind.as_str()) {
            agreement.confirmed = true;
        }
        self.follow_bar_views();
    }

    /// Withdraws the agreement given to a widget.
    pub fn forbid_external(&mut self, kind: &WidgetKind) {
        self.settings.external_access.remove(kind.as_str());
        self.follow_bar_views();
    }

    /// Whether the person gave `kind` an agreement and did not withdraw it, even if it asks
    /// for something else by now.
    pub fn has_agreement(&self, kind: &WidgetKind) -> bool {
        self.settings.external_access.contains_key(kind.as_str())
    }

    /// The widgets that were given an agreement, those no longer installed included.
    pub fn external_agreements(&self) -> Vec<WidgetKind> {
        let ids = self.settings.external_access.keys();
        ids.filter_map(|id| WidgetKind::parse(id)).collect()
    }

    /// Records the state of a widget's program and returns whether it changed.
    pub fn set_external_state(&mut self, kind: &WidgetKind, state: State) -> bool {
        self.external_states.insert(kind.clone(), state.clone()) != Some(state)
    }

    /// Records under which names, declared or not, Windows keeps something for a widget, and returns
    /// whether that changed.
    pub fn set_external_filled(&mut self, kind: &WidgetKind, filled: BTreeSet<String>) -> bool {
        let former = self.external_filled.insert(kind.clone(), filled.clone());
        former.unwrap_or_default() != filled
    }

    /// The installed widgets that have a program, in good order only.
    ///
    /// The app reads this again only when it is told that something changed. So whatever
    /// changes what is read here, the tiles, the screens, the settings or the agreements, goes
    /// through the app's `sync_and_publish_later`, which tells it; the folders have their own.
    pub fn external_programs(&self) -> Vec<ExternalProgram> {
        let mut programs = Vec::new();
        for found in &self.external {
            let Ok(manifest) = &found.manifest else {
                continue;
            };
            let kind = WidgetKind::parse(&found.folder).filter(|_| manifest.program.is_some());
            let (Some(kind), Some(access)) = (kind, Access::of(manifest)) else {
                continue;
            };
            programs.push(ExternalProgram {
                allowed: self.covers(&found.folder, manifest),
                placed: false,
                revision: found.revision,
                values: self.given(&found.folder, manifest),
                names: Names::of(manifest),
                access,
                kind,
            });
        }
        if !programs.is_empty() {
            let placed = self.placed();
            for one in &mut programs {
                one.placed = placed.iter().any(|tile| tile.instance.kind == one.kind)
                    || self.is_in_bar(&one.kind);
            }
        }
        programs
    }

    /// The revision of the files of `kind`, if its views may have the data of its program now.
    pub fn data_revision(&self, kind: &WidgetKind) -> Option<u32> {
        let found = self.installed(kind).filter(|_| self.is_allowed(kind));
        found.map(|found| found.revision)
    }

    /// What the view and the program of `kind` receive as settings: the stored values and the
    /// defaults, with each place as `{ name, lat, lon }`, or `null` when there is none and
    /// until the person agrees. Empty when it is not installed without error.
    pub fn given_values(&self, kind: &WidgetKind) -> Values {
        let manifest = self.manifest(kind);
        manifest.map_or_else(Values::new, |m| self.given(kind.as_str(), m))
    }

    fn given(&self, id: &str, manifest: &Manifest) -> Values {
        let values = self.external_values(id, manifest);
        let allowed = self.covers(id, manifest);
        given(
            &manifest.settings,
            values,
            allowed,
            self.settings.place.as_ref(),
        )
    }

    /// The values of a widget's settings, defaults included.
    fn external_values(&self, id: &str, manifest: &Manifest) -> Values {
        let none = Values::new();
        let stored = self.settings.external.get(id).unwrap_or(&none);
        let mut values = effective(&manifest.settings, stored);
        let filled = self.filled(id);
        for spec in manifest.settings.iter().filter(|spec| spec.is_secret()) {
            let there = filled.is_some_and(|ids| ids.contains(&spec.id));
            values.insert(spec.id.clone(), there.into());
        }
        values
    }

    /// The settings of widget `id` for which Windows keeps something, declared or not.
    fn filled(&self, id: &str) -> Option<&BTreeSet<String>> {
        let mut filled = self.external_filled.iter();
        Some(filled.find(|(kind, _)| kind.as_str() == id)?.1)
    }

    /// Whether the widget may run as its folder is now: it is installed without error, and
    /// asks nothing or nothing the person did not agree to.
    pub fn is_allowed(&self, kind: &WidgetKind) -> bool {
        self.manifest(kind)
            .is_some_and(|manifest| self.covers(kind.as_str(), manifest))
    }

    /// Whether the agreement given to widget `id` covers all that `manifest` asks.
    fn covers(&self, id: &str, manifest: &Manifest) -> bool {
        let given = self.settings.external_access.get(id);
        Access::of(manifest).is_none_or(|wanted| given.is_some_and(|given| given.covers(&wanted)))
    }

    /// The sizes a tile of `kind` may take; `None` when the widget is not installed or its
    /// folder is in error.
    pub fn allowed(&self, kind: &WidgetKind) -> Option<Allowed> {
        built_in_sizes(kind.as_str()).or_else(|| Some(self.manifest(kind)?.sizes.clone()))
    }

    /// The size of a new tile of `kind`: the smallest its widget allows, [`Size::SMALL`]
    /// for a widget that is not there.
    pub fn smallest_size(&self, kind: &WidgetKind) -> Size {
        self.allowed(kind).map_or(Size::SMALL, |a| a.smallest())
    }

    /// Adds a tile of `kind`, at the smallest size its widget allows, at the first free cell
    /// of `monitor`, never on another screen. Allowed while locked.
    ///
    /// # Errors
    ///
    /// [`Refusal::BadKind`] when the widget is not there or its folder is in error,
    /// [`Refusal::NoRoom`] when that screen is unknown or no free cell on it can hold the tile.
    pub fn add_smallest(
        &mut self,
        kind: &WidgetKind,
        monitor: &MonitorId,
    ) -> Result<InstanceId, Refusal> {
        let size = self.allowed(kind).ok_or(Refusal::BadKind)?.smallest();
        if !self.monitors.iter().any(|m| m.id == *monitor) {
            return Err(Refusal::NoRoom);
        }
        self.add_on(kind.clone(), size, monitor)
    }

    /// The folder of widget `kind` as last read, good or in error; `None` when there is none.
    pub fn installed(&self, kind: &WidgetKind) -> Option<&Found> {
        self.external.iter().find(|f| f.folder == kind.as_str())
    }

    /// The installed widgets as the snapshot lists them.
    pub(super) fn external_views(&self) -> Vec<ExternalView> {
        self.external
            .iter()
            .map(|f| self.external_view(f))
            .collect()
    }

    pub(super) fn manifest(&self, kind: &WidgetKind) -> Option<&Manifest> {
        self.installed(kind)?.manifest.as_ref().ok()
    }

    fn external_state(&self, id: &str) -> State {
        let mut states = self.external_states.iter();
        let state = states.find(|(kind, _)| kind.as_str() == id);
        state.map_or(State::Idle, |(_, state)| state.clone())
    }

    fn external_view(&self, found: &Found) -> ExternalView {
        let id = found.folder.clone();
        let keeps_secrets = self.filled(&id).is_some_and(|ids| !ids.is_empty());
        match &found.manifest {
            Ok(m) => {
                let allowed = self.covers(&id, m);
                let agreement = self.settings.external_access.get(&id);
                let before = agreement.filter(|_| !allowed);
                let values = self.external_values(&id, m);
                ExternalView {
                    name: m.name.clone(),
                    description: m.description.clone(),
                    version: m.version.clone(),
                    author: m.author.clone(),
                    icon: m.icon.clone(),
                    sizes: m.sizes.offered(),
                    size_range: match m.sizes {
                        Allowed::Range { min, max } => Some(SizeRange { min, max }),
                        Allowed::List(_) => None,
                    },
                    settings: m.settings.clone(),
                    hidden: hidden(&m.settings, &values),
                    note: m.note.clone(),
                    access: Access::of(m),
                    allowed,
                    allowed_before: before.is_some(),
                    replaced: before.is_some_and(|before| before.access.version == m.version),
                    keeps_secrets,
                    program: m.program.as_ref().map(|_| self.external_state(&id)),
                    bar: self.external_bar(&id, m),
                    values,
                    given: self.given(&id, m),
                    error: None,
                    revision: found.revision,
                    id,
                }
            }
            Err(error) => ExternalView {
                name: id.clone(),
                description: String::new(),
                version: None,
                author: None,
                icon: None,
                sizes: Vec::new(),
                size_range: None,
                settings: Vec::new(),
                hidden: Vec::new(),
                note: None,
                access: None,
                allowed: false,
                allowed_before: false,
                replaced: false,
                keeps_secrets,
                program: None,
                bar: None,
                values: Values::new(),
                given: Values::new(),
                error: Some(error.clone()),
                revision: found.revision,
                id,
            },
        }
    }
}

/// Good widgets first, by name without case nor accents; folders in error after, by folder.
fn order(found: &Found) -> (bool, String, String) {
    let name = found
        .manifest
        .as_ref()
        .map_or(&found.folder, |manifest| &manifest.name);
    (
        found.manifest.is_err(),
        normalize(name),
        found.folder.clone(),
    )
}
