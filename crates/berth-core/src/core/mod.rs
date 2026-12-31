//! The single state holder: settings, monitors and published data.
//!
//! `Core` is pure: it never touches disk, Windows or Tauri. The app wraps it,
//! saves `settings()` after an intent and publishes `snapshot()`. Intents that
//! move or add tiles live in `intents`, the weather refresh cycle in `refresh`,
//! the top bar in `bar`, the dock in `dock` and installed widgets in `external`.

#[cfg(test)]
mod add_tests;
mod aircraft;
mod bar;
#[cfg(test)]
mod bar_tests;
mod dock;
#[cfg(test)]
mod dock_hide_tests;
mod dock_layout;
#[cfg(test)]
mod dock_scope_tests;
#[cfg(test)]
mod dock_target_tests;
#[cfg(test)]
mod dock_tests;
#[cfg(test)]
mod dock_visibility_tests;
mod external;
mod external_bar;
#[cfg(test)]
mod external_bar_tests;
#[cfg(test)]
mod external_tests;
mod frames;
#[cfg(test)]
mod frames_tests;
mod intents;
mod lol;
mod mercedes;
mod refresh;
mod resize;
#[cfg(test)]
mod resize_tests;
#[cfg(test)]
mod scale_tests;
#[cfg(test)]
mod size_tests;
#[cfg(test)]
mod tests;
mod whats_new;
#[cfg(test)]
mod whats_new_tests;
mod windows;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use crate::appearance::accent::{self, parse_hex, AccentChoice, Rgb};
use crate::bar::{
    tray_view, BarPanelView, Fullscreen, MonitorBrightness, NetworkView, StatusView, Toggle,
    TrayIcon,
};
use crate::dock::{normalize, AppKey, DockEntry, RunningApp};
use crate::external::life::State;
use crate::layout::{
    fits, grid_of, is_free, nearest_free, primary_of, resolve, Allowed, Cell, Grid, Instance,
    InstanceId, MonitorId, MonitorInfo, Placed, Rect, Size, WidgetKind,
};
use crate::media::MediaState;
use crate::meters::NETWORK_KIND;
use crate::settings::{
    Motion, Settings, ThemeChoice, TransparencyMode, TransparencySlider, WIDGET_PCT_MAX,
    WIDGET_PCT_MIN,
};
use crate::snapshot::{
    BarView, HotkeyState, SearchView, SettingsView, Snapshot, SnapshotAppearance, SystemAccent,
    TileView,
};
use crate::update::UpdateView;
use crate::weather::WeatherView;
use crate::whats_new::{Release, WhatsNewView};

pub use crate::snapshot::ActiveApp;
pub use bar::BarPlacement;
pub use dock_layout::{DockPlacement, DockReveal};
pub use external::{ExternalProgram, Found, Stood};
pub use external_bar::BarError;
pub use frames::{GalleryAnchor, TileFrame};
pub use refresh::WeatherRequest;
pub use resize::{Fit, ResizeTarget};

/// Largest serialized size of one widget's data, in bytes.
pub const WIDGET_DATA_MAX: usize = 64 * 1024;

/// Why a widget's data was refused. The previous value stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum WidgetDataError {
    /// The serialized value exceeds [`WIDGET_DATA_MAX`].
    #[error("widget data is {bytes} bytes, over the {WIDGET_DATA_MAX} byte limit")]
    TooLarge {
        /// Serialized size of the refused value.
        bytes: usize,
    },
}

/// Why an intent was refused. Nothing changes when one is returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "camelCase")]
pub enum Refusal {
    /// No free cell can hold the tile.
    #[error("no room on the grid")]
    NoRoom,
    /// The layout is locked.
    #[error("the layout is locked")]
    Locked,
    /// No instance has this identifier.
    #[error("unknown widget instance")]
    UnknownInstance,
    /// The app is neither pinned nor running.
    #[error("unknown app")]
    UnknownApp,
    /// The widget kind is not a valid id.
    #[error("invalid widget kind")]
    BadKind,
    /// The program of a file manager is empty.
    #[error("no program")]
    EmptyProgram,
    /// The Files slot is not an app to unpin; it is hidden from the settings.
    #[error("the Files slot cannot be unpinned")]
    FilesSlot,
    /// A colour is not `#rrggbb`.
    #[error("not a #rrggbb colour")]
    BadColour,
    /// The pending UAC prompt is listed in the dock, not an app to pin or move.
    #[error("the elevation prompt is not an app")]
    ElevationPrompt,
    /// No such setting on the installed widget, a value it does not accept, or a tile
    /// size it does not allow.
    #[error("not a value this widget accepts")]
    BadValue,
}

/// The state holder views render from and send intents to.
#[derive(Debug)]
pub struct Core {
    settings: Settings,
    monitors: Vec<MonitorInfo>,
    weather: WeatherView,
    weather_generation: u64,
    media: Option<MediaState>,
    fullscreen: Fullscreen,
    maximized_on: Option<MonitorId>,
    /// The monitors whose dock the pointer revealed, in the order revealed.
    dock_revealed: Vec<MonitorId>,
    /// The visible frame of the window in front, Berth's own windows aside, as the app
    /// last read it; `None` for none, the desktop or a minimized window.
    front_rect: Option<Rect>,
    /// Each dock's plate, as its view last reported it: the shell, at rest.
    dock_plates: Vec<(MonitorId, Rect)>,
    active_app: Option<ActiveApp>,
    /// The open bar panel, as the app last told it.
    bar_panel: Option<BarPanelView>,
    tray: Vec<TrayIcon>,
    status: StatusView,
    /// The status bubble shows the network: its source measures even with no widget.
    network_watch: bool,
    /// The Windows accent palette, as the shell last read it.
    system_accent: Option<[Rgb; 8]>,
    running: Vec<RunningApp>,
    active_key: Option<AppKey>,
    /// The monitor of the window in front, `None` when unknown.
    active_monitor: Option<MonitorId>,
    pinned_icons: HashMap<AppKey, String>,
    brightness: Vec<MonitorBrightness>,
    hotkey: HotkeyState,
    widget_data: BTreeMap<WidgetKind, serde_json::Value>,
    app_version: String,
    update: UpdateView,
    /// The installed widgets, in the order the snapshot lists them.
    external: Vec<Found>,
    /// The state of the programs that were started once; not stored.
    external_states: BTreeMap<WidgetKind, State>,
    /// The lines the widgets gave the bar; not stored.
    external_bars: BTreeMap<WidgetKind, external_bar::Kept>,
    /// The secrets and accounts that Windows keeps for each widget, by setting id: only that
    /// they are there. Not stored.
    external_filled: BTreeMap<WidgetKind, BTreeSet<String>>,
    /// The notes files that ship with the app, as the app listed them.
    releases: Vec<Release>,
    /// The « Quoi de neuf » window waiting to open; cleared when it closes.
    whats_new_pending: Option<WhatsNewView>,
}

impl Core {
    /// Builds a core from loaded settings (clamped) and the connected monitors.
    ///
    /// The primary monitor is the one flagged `primary`, else the first. The
    /// weather starts loading when the settings hold a place.
    ///
    /// # Panics
    ///
    /// When `monitors` is empty: a desktop always has at least one monitor.
    pub fn new(settings: Settings, monitors: Vec<MonitorInfo>, app_version: &str) -> Core {
        assert!(!monitors.is_empty(), "Core needs at least one monitor");
        let mut settings = settings.clamped();
        let files_key = settings.file_manager.key();
        settings.dock = normalize(std::mem::take(&mut settings.dock), &files_key);
        let mut core = Core {
            settings,
            monitors,
            weather: WeatherView::Unset,
            weather_generation: 0,
            media: None,
            fullscreen: Fullscreen::default(),
            maximized_on: None,
            dock_revealed: Vec::new(),
            front_rect: None,
            dock_plates: Vec::new(),
            active_app: None,
            bar_panel: None,
            tray: Vec::new(),
            status: StatusView {
                volume: None,
                network: NetworkView::Unknown,
                battery: None,
                outputs: Vec::new(),
                bluetooth: Toggle::Absent,
                dark_mode: None,
                dnd: None,
            },
            network_watch: false,
            system_accent: None,
            running: Vec::new(),
            active_key: None,
            active_monitor: None,
            pinned_icons: HashMap::new(),
            brightness: Vec::new(),
            hotkey: HotkeyState::Off,
            widget_data: BTreeMap::new(),
            app_version: app_version.to_owned(),
            update: UpdateView::Idle,
            external: Vec::new(),
            external_states: BTreeMap::new(),
            external_bars: BTreeMap::new(),
            external_filled: BTreeMap::new(),
            releases: Vec::new(),
            whats_new_pending: None,
        };
        core.sync_brightness();
        core.set_place(core.settings.place.clone());
        core
    }

    /// Returns the network state the core last stored.
    pub fn network(&self) -> NetworkView {
        self.status.network.clone()
    }

    /// Returns the settings to persist.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Returns where every tile is shown, ordered by instance id.
    pub fn placed(&self) -> Vec<Placed> {
        resolve(
            &self.settings.instances,
            &self.monitors,
            self.settings.widget_pct,
            &self.dock_strips(),
            &|kind| self.allowed(kind),
        )
    }

    /// Stores the data a widget's source produced; the snapshot carries it by kind. Returns
    /// whether it is not what the kind had already.
    ///
    /// # Errors
    ///
    /// [`WidgetDataError::TooLarge`] when the serialized value exceeds
    /// [`WIDGET_DATA_MAX`]; the previous value is kept.
    pub fn set_widget_data(
        &mut self,
        kind: &WidgetKind,
        value: serde_json::Value,
    ) -> Result<bool, WidgetDataError> {
        let bytes = serde_json::to_vec(&value).map_or(usize::MAX, |v| v.len());
        if bytes > WIDGET_DATA_MAX {
            return Err(WidgetDataError::TooLarge { bytes });
        }
        if self.widget_data.get(kind) == Some(&value) {
            return Ok(false);
        }
        self.widget_data.insert(kind.clone(), value);
        Ok(true)
    }

    /// Drops the data held for a widget kind.
    pub fn clear_widget_data(&mut self, kind: &WidgetKind) {
        self.widget_data.remove(kind);
    }

    /// Whether a widget of this kind is shown: a tile placed in the settings, or a widget
    /// in the top bar. A source measures or asks the network only while it is.
    pub fn wants(&self, kind: &WidgetKind) -> bool {
        self.settings.instances.iter().any(|i| &i.kind == kind)
            || self.settings.bar_widgets.contains(kind)
            || (self.network_watch && kind.as_str() == NETWORK_KIND)
    }

    /// Sets whether the status bubble shows the network: [`wants`](Self::wants) the network
    /// source while it does, so the bubble has a throughput to show.
    pub fn set_network_watch(&mut self, on: bool) {
        self.network_watch = on;
    }

    /// Builds the snapshot the views render.
    pub fn snapshot(&self) -> Snapshot {
        let s = &self.settings;
        let placed = self.placed();
        let shown = as_shown(placed.clone());
        let tiles = placed.iter().map(|p| self.tile_view(p, &shown)).collect();
        Snapshot {
            settings: SettingsView {
                surface: s.surface(),
                theme: s.theme,
                accent: s.accent,
                accent_custom: s.accent_custom.clone(),
                transparency: s.transparency,
                worn: s.transparency.worn(),
                motion: s.motion,
                widget_pct: s.widget_pct,
                locked: s.locked,
                autostart: s.autostart,
                place: s.place.clone(),
                bar_pct: s.bar_pct,
                fullscreen_hides_bar: s.fullscreen_hides_bar,
                dock_pct: s.dock_pct,
                dock_gap: s.dock_gap,
                dock_magnify: s.dock_magnify,
                dock_screens: s.dock_screens,
                dock_apps: s.dock_apps,
                dock_hide: s.dock_hide,
                search_hotkey: s.search_hotkey,
                window_gap: s.window_gap,
                aircraft: s.aircraft.view(),
                lol: s.lol,
                mercedes: s.mercedes.view(),
                bar_widgets: s.bar_widgets.clone(),
                file_manager: s.file_manager.clone(),
                files_in_dock: s.dock.contains(&DockEntry::Files),
            },
            appearance: SnapshotAppearance {
                accent: self.resolved_accent(),
                system_accent: self.system_accent.map(|palette| {
                    let view = accent::resolve(AccentChoice::Windows, Rgb(0, 0, 0), Some(palette));
                    SystemAccent {
                        light: view.light.accent,
                        dark: view.dark.accent,
                    }
                }),
            },
            tiles,
            weather: self.weather.clone(),
            media: self.media.clone(),
            bar: BarView {
                app: self.active_app.clone(),
                tray: tray_view(&self.tray, &s.tray_pinned),
                status: self.status.clone(),
                brightness: self.brightness.clone(),
                panel: self.bar_panel.clone(),
            },
            dock: self.dock_snapshot(),
            search: SearchView {
                hotkey: self.hotkey,
            },
            widgets: self.widget_data.clone(),
            external: self.external_views(),
            app_version: self.app_version.clone(),
            update: self.update.clone(),
            whats_new: self
                .whats_new_on_demand()
                .and_then(|v| v.versions.into_iter().next()),
        }
    }

    /// Replaces the connected monitors. An empty list is ignored: the last
    /// known monitors stay, so tiles are never dropped by a transient event.
    pub fn set_monitors(&mut self, monitors: Vec<MonitorInfo>) {
        if !monitors.is_empty() {
            let present: Vec<MonitorId> = monitors.iter().map(|m| m.id.clone()).collect();
            self.fullscreen.forget_monitors_except(&present);
            self.monitors = monitors;
            self.forget_stale_reveal();
            self.sync_brightness();
        }
    }

    /// Locks or unlocks the layout.
    pub fn set_locked(&mut self, locked: bool) {
        self.settings.locked = locked;
    }

    /// Sets the theme of Berth's windows; Windows' own theme is left alone.
    pub fn set_theme(&mut self, theme: ThemeChoice) {
        self.settings.theme = theme;
    }

    /// Sets the accent colour of Berth's windows.
    pub fn set_accent(&mut self, accent: AccentChoice) {
        self.settings.accent = accent;
    }

    /// Sets the free colour behind the « Personnalisée » accent; stored as lowercase `#rrggbb`.
    ///
    /// # Errors
    ///
    /// A message when `hex` is not `#rrggbb`; the stored colour is kept.
    pub fn set_accent_custom(&mut self, hex: &str) -> Result<(), String> {
        let rgb = parse_hex(hex).ok_or_else(|| format!("not a #rrggbb colour: {hex:?}"))?;
        self.settings.accent_custom = rgb.hex();
        Ok(())
    }

    /// The accent in both themes, from the choice, the free colour and the Windows palette.
    fn resolved_accent(&self) -> crate::appearance::accent::AccentView {
        let custom = parse_hex(&self.settings.accent_custom).unwrap_or(Rgb(0xd6, 0x54, 0x3d));
        accent::resolve(self.settings.accent, custom, self.system_accent)
    }

    /// Moves one « Transparence » slider, clamped to `0..=100`: 0 is opaque, 100 no background.
    pub fn set_transparency(&mut self, slider: TransparencySlider, pct: u16) {
        self.settings.transparency.set(slider, pct);
    }

    /// Chooses between one transparency for all of Berth and one per part. Both sets of
    /// values are kept.
    pub fn set_transparency_mode(&mut self, mode: TransparencyMode) {
        self.settings.transparency.mode = mode;
    }

    /// Sets how much Berth's windows move.
    pub fn set_motion(&mut self, motion: Motion) {
        self.settings.motion = motion;
    }

    /// Sets the widget scale, clamped to the allowed range. Stored cells stay.
    pub fn set_widget_pct(&mut self, pct: u16) {
        self.settings.widget_pct = pct.clamp(WIDGET_PCT_MIN, WIDGET_PCT_MAX);
    }

    /// Turns the global search shortcut on or off in the settings.
    pub fn set_search_hotkey(&mut self, on: bool) {
        self.settings.search_hotkey = on;
    }

    /// Records whether the shell managed to register the search shortcut.
    pub fn set_hotkey_state(&mut self, state: HotkeyState) {
        self.hotkey = state;
    }

    /// Turns start-with-Windows on or off.
    pub fn set_autostart(&mut self, on: bool) {
        self.settings.autostart = on;
    }

    /// Where Berth's own update stands.
    pub fn update(&self) -> &UpdateView {
        &self.update
    }

    /// Claims an update check: when one may run ([`UpdateView::wants_check`]), the state
    /// becomes [`UpdateView::Checking`] and it returns `true`. The periodic check and the
    /// user's go through here, so two never run at once.
    pub fn begin_update_check(&mut self) -> bool {
        let wants = self.update.wants_check();
        if wants {
            self.update = UpdateView::Checking;
        }
        wants
    }

    /// Stores where Berth's own update stands, to publish.
    pub fn set_update(&mut self, update: UpdateView) {
        self.update = update;
    }

    /// Stores the now-playing state to publish.
    pub fn set_media(&mut self, media: Option<MediaState>) {
        self.media = media;
    }

    fn primary(&self) -> &MonitorInfo {
        primary_of(&self.monitors).expect("Core always has a monitor")
    }

    /// Maps an id to a connected monitor, falling back to the primary.
    fn monitor_or_primary(&self, id: &MonitorId) -> &MonitorInfo {
        self.monitors
            .iter()
            .find(|m| &m.id == id)
            .unwrap_or_else(|| self.primary())
    }

    fn grid(&self, monitor: &MonitorInfo) -> Grid {
        grid_of(monitor, self.settings.widget_pct, &self.dock_strips())
    }

    /// The instances as shown right now, which is what blocks a new tile.
    fn effective(&self) -> Vec<Instance> {
        as_shown(self.placed())
    }

    /// Where an instance is shown, or would be if it had room.
    fn shown(&self, id: InstanceId) -> Option<(&MonitorInfo, Cell)> {
        let stored = self.settings.instances.iter().find(|i| i.id == id)?;
        match self.placed().iter().find(|p| p.instance.id == id) {
            Some(p) => Some((self.monitor_or_primary(&p.shown_on), p.cell)),
            None => Some((self.monitor_or_primary(&stored.monitor), stored.cell)),
        }
    }

    /// The cell a tile of `size` would take where `id` is shown: its own
    /// cell when it fits, else the nearest free one.
    fn room_for(&self, id: InstanceId, size: Size) -> Option<Cell> {
        let (monitor, cell) = self.shown(id)?;
        let (grid, others) = (self.grid(monitor), self.effective());
        room_near(&others, &monitor.id, &grid, cell, size, id)
    }

    /// A placed tile as the views need it. A widget that is not there offers the size it
    /// is shown at, and no other. `shown` is every tile as shown, computed once for all of
    /// them: resolving the layout for each size offered made a snapshot slow.
    fn tile_view(&self, placed: &Placed, shown: &[Instance]) -> TileView {
        let id = placed.instance.id;
        let allowed = self.allowed(&placed.instance.kind);
        let sizes = allowed
            .as_ref()
            .map_or_else(|| vec![placed.size], Allowed::offered);
        let monitor = &placed.shown_on;
        let grid = self.grid(self.monitor_or_primary(monitor));
        let has_room =
            |size: &Size| room_near(shown, monitor, &grid, placed.cell, *size, id).is_some();
        TileView {
            id,
            kind: placed.instance.kind.clone(),
            size: placed.size,
            can_grow: sizes.iter().copied().filter(has_room).collect(),
            sizes,
            resizable: !self.settings.locked && allowed.is_some_and(|a| !a.is_single()),
        }
    }
}

/// Placed tiles as instances standing where, and as large as, they are shown.
fn as_shown(placed: Vec<Placed>) -> Vec<Instance> {
    placed
        .into_iter()
        .map(|p| Instance {
            monitor: p.shown_on,
            cell: p.cell,
            size: p.size,
            ..p.instance
        })
        .collect()
}

/// The cell tile `id` would take at `size`: `cell` when it has room there among `others`,
/// else the nearest free one.
fn room_near(
    others: &[Instance],
    monitor: &MonitorId,
    grid: &Grid,
    cell: Cell,
    size: Size,
    id: InstanceId,
) -> Option<Cell> {
    if fits(grid, cell, size) && is_free(others, monitor, cell, size, Some(id)) {
        return Some(cell);
    }
    nearest_free(others, monitor, grid, cell, size, Some(id))
}
