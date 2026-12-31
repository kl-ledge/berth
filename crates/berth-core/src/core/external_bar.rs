//! The installed widgets in the top bar: the line each one gives, kept until the next.
//!
//! Nothing of it is stored: a line is made again each time Berth starts.

use serde_json::Value;

use crate::external::bar::{self, BadLine, BarLine, BarState, Read};
use crate::external::Manifest;
use crate::layout::WidgetKind;
use crate::snapshot::ExternalBar;

use super::{Core, Found};

/// Why a line is not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BarError {
    /// The bar does not run the view of this widget ([`Core::bar_views`]).
    #[error("the bar does not show this widget")]
    NotWanted,
    /// The line itself is wrong.
    #[error(transparent)]
    Bad(#[from] BadLine),
}

/// What is kept of one widget, from the first time the bar runs its view. The counts never go
/// back: a bar compares them with those it saw.
#[derive(Debug, Default)]
pub(super) struct Kept {
    state: BarState,
    flashes: u32,
    attempt: u32,
    /// Whether the bar runs its view.
    runs: bool,
}

impl Core {
    /// The widgets whose view runs for the bar, in bar order: those chosen for it that are
    /// installed without error, declare `bar`, and may run.
    pub fn bar_views(&self) -> Vec<WidgetKind> {
        let chosen = self.settings.bar_widgets.iter();
        chosen
            .filter(|kind| self.runs_in_bar(kind))
            .cloned()
            .collect()
    }

    fn runs_in_bar(&self, kind: &WidgetKind) -> bool {
        self.is_in_bar(kind) && self.is_allowed(kind)
    }

    /// Whether `kind` is chosen for the bar and has a line there, agreed to or not.
    pub(super) fn is_in_bar(&self, kind: &WidgetKind) -> bool {
        self.settings.bar_widgets.contains(kind)
            && self.manifest(kind).is_some_and(|m| m.bar.is_some())
    }

    /// Whether the bar runs the view of `kind` that was loaded with `revision` and `attempt`.
    pub fn is_bar_view(&self, kind: &WidgetKind, revision: u32, attempt: u32) -> bool {
        self.bar_view(kind) == Some((revision, attempt))
    }

    /// Reads a line as [`Core::set_bar_line`] does, for the settings to show; nothing is kept.
    ///
    /// # Errors
    ///
    /// The field at fault.
    pub fn read_bar_line(
        &self,
        kind: &WidgetKind,
        value: &Value,
    ) -> Result<Option<BarLine>, BadLine> {
        Ok(self.read_line(kind, value)?.map(|read| read.line))
    }

    /// Reads a line of `kind`, without its menu when no program would answer.
    fn read_line(&self, kind: &WidgetKind, value: &Value) -> Result<Option<Read>, BadLine> {
        let mut read = bar::read(value)?;
        let acts = self.manifest(kind).is_some_and(|m| m.program.is_some());
        if let Some(read) = read.as_mut().filter(|_| !acts) {
            read.line.menu.clear();
        }
        Ok(read)
    }

    /// Records that the page that ran every view died: each is loaded again by the next one.
    /// Returns whether the snapshot changed.
    pub fn bar_views_gone(&mut self) -> bool {
        let mut changed = false;
        for kept in self.external_bars.values_mut().filter(|kept| kept.runs) {
            kept.state = BarState::Waiting;
            kept.attempt = kept.attempt.wrapping_add(1);
            changed = true;
        }
        changed
    }

    /// Takes the line that the view of `kind` returned, and returns whether the snapshot
    /// changed. `revision` and `attempt` are those the view was loaded with: a line may come
    /// after its view was replaced. A view that was ended is not heard until it is loaded again.
    ///
    /// # Errors
    ///
    /// [`BarError::NotWanted`] for a widget not in [`Core::bar_views`] or a former view of it, [`BarError::Bad`] for a
    /// wrong line; what is shown stays.
    pub fn set_bar_line(
        &mut self,
        kind: &WidgetKind,
        revision: u32,
        attempt: u32,
        value: &Value,
    ) -> Result<bool, BarError> {
        if !self.is_bar_view(kind, revision, attempt) {
            return Err(BarError::NotWanted);
        }
        let read = self.read_line(kind, value)?;
        let kept = self.external_bars.entry(kind.clone()).or_default();
        if kept.state == BarState::Stopped {
            return Ok(false);
        }
        let (state, flash) = match read {
            Some(read) => (BarState::Shown(read.line), read.flash),
            None => (BarState::Hidden, false),
        };
        if state == kept.state {
            return Ok(false);
        }
        // The first line is no news: the bar just opened, or the view was just loaded.
        if flash && kept.state != BarState::Waiting {
            kept.flashes = kept.flashes.wrapping_add(1);
        }
        kept.state = state;
        Ok(true)
    }

    /// Whether the line shown of `kind` offers `action` with `payload` in its menu, and the
    /// person may choose it.
    pub fn offers_bar_action(&self, kind: &WidgetKind, action: &str, payload: &Value) -> bool {
        let kept = self.external_bars.get(kind);
        let Some(BarState::Shown(line)) = kept.map(|kept| &kept.state) else {
            return false;
        };
        let mut menu = line.menu.iter().filter(|entry| !entry.disabled);
        menu.any(|entry| entry.action == action && entry.payload == *payload)
    }

    /// The revision and the attempt of the view that the bar runs for `kind` now, if any.
    pub fn bar_view(&self, kind: &WidgetKind) -> Option<(u32, u32)> {
        let mut found = self.external.iter().filter(|_| self.runs_in_bar(kind));
        let found = found.find(|found| found.folder == kind.as_str())?;
        let attempt = self.external_bars.get(kind).map_or(0, |kept| kept.attempt);
        Some((found.revision, attempt))
    }

    /// As [`Core::bar_view`], only for a view that answered since it was loaded: another may
    /// have no frame yet.
    pub fn bar_running(&self, kind: &WidgetKind) -> Option<(u32, u32)> {
        let kept = self.external_bars.get(kind)?;
        self.bar_view(kind)
            .filter(|_| kept.state != BarState::Waiting)
    }

    /// Records that the view of `kind` loaded with `revision` and `attempt` was ended; returns
    /// whether the snapshot changed. Not when another took its place meanwhile.
    pub fn bar_stopped(&mut self, kind: &WidgetKind, revision: u32, attempt: u32) -> bool {
        if !self.is_bar_view(kind, revision, attempt) {
            return false;
        }
        let kept = self.external_bars.entry(kind.clone()).or_default();
        std::mem::replace(&mut kept.state, BarState::Stopped) != BarState::Stopped
    }

    /// Has the view of `kind` loaded again; returns whether the snapshot changed.
    pub fn bar_reload(&mut self, kind: &WidgetKind) -> bool {
        if !self.runs_in_bar(kind) {
            return false;
        }
        let kept = self.external_bars.entry(kind.clone()).or_default();
        kept.state = BarState::Waiting;
        kept.attempt = kept.attempt.wrapping_add(1);
        true
    }

    /// Follows which views run for the bar: forgets the lines of those that no longer do, and
    /// counts one that comes back as loaded again, so that a late line of the former is refused.
    pub(super) fn follow_bar_views(&mut self) {
        let running = self.bar_views();
        for (kind, kept) in &mut self.external_bars {
            let runs = running.contains(kind);
            if !runs {
                kept.state = BarState::Waiting;
            } else if !kept.runs {
                kept.attempt = kept.attempt.wrapping_add(1);
            }
            kept.runs = runs;
        }
        for kind in running {
            let first = || Kept {
                runs: true,
                ..Kept::default()
            };
            self.external_bars.entry(kind).or_insert_with(first);
        }
    }

    /// Forgets the lines of the widgets whose files are not those of `former`.
    pub(super) fn forget_former_lines(&mut self, former: &[Found]) {
        let revision = |all: &[Found], kind: &WidgetKind| {
            let found = all.iter().find(|found| found.folder == kind.as_str());
            found.map(|found| found.revision)
        };
        for (kind, kept) in &mut self.external_bars {
            if revision(former, kind) != revision(&self.external, kind) {
                kept.state = BarState::Waiting;
            }
        }
        self.follow_bar_views();
    }

    /// The widget `id` as the bar, its editor and the settings show it.
    pub(super) fn external_bar(&self, id: &str, manifest: &Manifest) -> Option<ExternalBar> {
        let hint = manifest.bar.as_ref()?.hint.clone();
        let mut all = self.external_bars.iter();
        let kept = all.find(|(kind, _)| kind.as_str() == id);
        Some(ExternalBar {
            hint,
            state: kept.map_or(BarState::Waiting, |(_, kept)| kept.state.clone()),
            flashes: kept.map_or(0, |(_, kept)| kept.flashes),
            attempt: kept.map_or(0, |(_, kept)| kept.attempt),
        })
    }
}
