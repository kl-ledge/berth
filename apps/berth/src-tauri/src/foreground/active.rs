//! The record of the application in front: pure bookkeeping, tested without windows.

use berth_core::snapshot::ActiveApp;
use berth_shell::{AppInfo, WindowHandle};

use crate::png::{png_data_url, png_id};

/// The bar's name for the Start menu, whose executable names itself after Windows.
const START_MENU: &str = "Démarrer";

/// What is known of the application in front.
#[derive(Debug, Default)]
pub(super) struct Active {
    /// The foreign window in front; `None` on the desktop and on the Start menu.
    pub(super) window: Option<WindowHandle>,
    /// Its process, when Windows revealed it.
    pub(super) pid: Option<u32>,
    /// The window that was in front when the Start menu opened, `None` on the desktop.
    /// Read only while `app` is the Start menu.
    before_start: Option<WindowHandle>,
    /// What the core was last given.
    pub(super) app: Option<ActiveApp>,
    /// The icon's id and `data:` URL.
    pub(super) icon: Option<(String, String)>,
    /// The last window list: ids and their windows.
    pub(super) listed: Vec<(u32, WindowHandle)>,
    /// The id the next listed window gets; ids are never reused.
    pub(super) next_id: u32,
    /// Whether a foreground change was recorded; the reading at start then counts no more.
    pub(super) seen: bool,
}

impl Active {
    /// Records `window` in front (`None`: the desktop) and what owns it. Returns the app to
    /// give the core when it changed. `initial` marks the reading at start, which a later
    /// foreground change may overtake.
    pub(super) fn record(
        &mut self,
        window: Option<WindowHandle>,
        info: Option<AppInfo>,
        initial: bool,
    ) -> Option<Option<ActiveApp>> {
        if initial && self.seen {
            return None;
        }
        self.seen = true;
        let pid = info.as_ref().map(|i| i.pid);
        if pid != self.pid {
            self.listed.clear();
        }
        // A window whose application is unknown is not shown, so no action may target it.
        self.window = window.filter(|_| info.is_some());
        self.pid = pid;
        let app = info.map(|info| ActiveApp {
            icon_id: info.icon_png.as_deref().map(|png| self.keep_icon(png)),
            name: info.name,
            start_menu: false,
        });
        if app.as_ref().is_none_or(|a| a.icon_id.is_none()) {
            self.icon = None;
        }
        self.give(app)
    }

    /// Records the Start menu in front: a name, and nothing that an action may target.
    /// Returns the app to give the core, as [`Active::record`] does.
    pub(super) fn record_start_menu(&mut self, initial: bool) -> Option<Option<ActiveApp>> {
        if initial && self.seen {
            return None;
        }
        self.seen = true;
        if !self.on_start_menu() {
            self.before_start = self.window;
        }
        self.listed.clear();
        self.window = None;
        self.pid = None;
        self.icon = None;
        self.give(Some(ActiveApp {
            name: START_MENU.to_owned(),
            icon_id: None,
            start_menu: true,
        }))
    }

    /// Whether the Start menu is what the bar names.
    fn on_start_menu(&self) -> bool {
        self.app.as_ref().is_some_and(|app| app.start_menu)
    }

    /// What was in front before the Start menu (`Some(None)`: the desktop), while the bar
    /// still names the Start menu.
    pub(super) fn left_start_menu(&self) -> Option<Option<WindowHandle>> {
        self.on_start_menu().then_some(self.before_start)
    }

    /// Keeps `app` as what the core knows; returns it when it changed.
    fn give(&mut self, app: Option<ActiveApp>) -> Option<Option<ActiveApp>> {
        (app != self.app).then(|| {
            self.app.clone_from(&app);
            app
        })
    }

    /// Whether `front`, the window in front now (and whether it is Berth's), is another
    /// window than the one recorded.
    pub(super) fn missed(&self, front: Option<(WindowHandle, bool)>) -> bool {
        front.is_some_and(|(window, own)| !own && self.window != Some(window))
    }

    /// Makes `png` the icon, encoding it only when its bytes changed; returns its id.
    fn keep_icon(&mut self, png: &[u8]) -> String {
        let id = png_id(png);
        if self.icon.as_ref().is_none_or(|(known, _)| *known != id) {
            self.icon = Some((id.clone(), png_data_url(png)));
        }
        id
    }

    /// Replaces the window list with `windows`, giving each a new id.
    pub(super) fn list(&mut self, windows: &[WindowHandle]) -> Vec<u32> {
        self.listed = windows
            .iter()
            .map(|&window| {
                self.next_id = self.next_id.wrapping_add(1);
                (self.next_id, window)
            })
            .collect();
        self.listed.iter().map(|&(id, _)| id).collect()
    }

    /// The window `id` names in the last list.
    pub(super) fn listed(&self, id: u32) -> Option<WindowHandle> {
        self.listed.iter().find(|&&(i, _)| i == id).map(|&(_, w)| w)
    }
}
