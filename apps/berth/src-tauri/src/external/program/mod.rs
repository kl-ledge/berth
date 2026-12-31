//! Runs the programs of the widgets that the person allowed. See ADR 0022.
//!
//! [`machine`] decides on one thread, with the rules of [`berth_core::external::life`];
//! [`launch`] starts a program from a [`copy`] of its folder and listens to it; what it
//! writes on its error output goes to its [`log`]. A program's data goes to the tiles of its
//! own widget, and never in the snapshot. Its secrets are in the [`Vault`].

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use berth_core::core::ExternalProgram;
use berth_core::external::calls::NO_REPLY;
use berth_core::external::life::State;
use berth_core::external::live::LiveView;
use berth_core::external::secret::Typed;
use berth_core::external::wire::{action_fits, Origin};
use berth_core::layout::{InstanceId, WidgetKind};
use berth_shell::{cache_dir, widget_secrets, widgets_dir, Launch};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::oneshot;

use super::left::Left;
use super::secrets::Windows;
use super::vault::{Told, Vault};
use super::{bar_host, folders, secrets};
use crate::app::{publish_snapshot_later, Shared};
use crate::windows;

mod copy;
mod gate;
mod last;
mod launch;
mod log;
mod machine;

pub(super) use launch::Renewed;

use last::Last;
use launch::Job;
use machine::{Machine, Msg, Places, World};

/// Folders under `%LOCALAPPDATA%\Berth`, each with one entry per widget: the copies that run,
/// what the programs keep, and their logs.
const COPIES: &str = "widget-run";
const DATA: &str = "widget-data";
const LOGS: &str = "widget-logs";

/// The file beside them that lists the widgets whose secrets Windows refused to delete.
const LEFT: &str = "widget-secrets-left.json";

/// Tells the tiles of a widget, and its page in the settings, its program's new data.
const DATA_EVENT: &str = "berth://external-data";

/// Tells the page of a widget in the settings its program's lists and lines.
const LIVE_EVENT: &str = "berth://external-live";

/// Longest wait for a program to be gone, before its widget is replaced or removed.
const HOLD: Duration = Duration::from_secs(5);

/// Longest wait at the end of Berth. Windows ends what is left with Berth itself.
const QUIT: Duration = Duration::from_millis(1500);

/// Between two tries to delete a copy that something still holds.
const SWEEP: Duration = Duration::from_secs(10);

/// What the app and its commands know of the programs.
pub struct Programs {
    tell: Sender<Msg>,
    /// The last data of each program, for a tile that opens.
    data: Mutex<Last>,
    /// The lists and lines of each program, for a page that opens.
    live: Mutex<BTreeMap<WidgetKind, LiveView>>,
    page: Mutex<Page>,
    /// The keys and accounts of the widgets.
    pub vault: Vault<Windows>,
}

/// The widget whose page the settings window shows.
#[derive(Debug, Default)]
struct Page {
    kind: Option<WidgetKind>,
    /// Whether the window is open, or about to be.
    open: bool,
}

impl Page {
    /// The window opens, or closes: closed, it shows no page.
    fn window(&mut self, open: bool) {
        self.open = open;
        if !open {
            self.kind = None;
        }
    }

    /// The view shows the page of `kind`. What it said just before its window closed may come
    /// after: it counts for nothing.
    fn shows(&mut self, kind: Option<WidgetKind>) {
        self.kind = kind.filter(|_| self.open);
    }
}

#[derive(Clone, Serialize)]
struct Data<'a> {
    widget: &'a str,
    /// Of the files that its program came from: a page may already show others.
    revision: u32,
    data: &'a Value,
}

#[derive(Clone, Serialize)]
struct LiveData<'a> {
    widget: &'a str,
    #[serde(flatten)]
    live: &'a LiveView,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Berth around the machine.
impl World for AppHandle {
    fn programs(&self) -> Vec<(ExternalProgram, bool)> {
        let programs = self.state::<Shared>().lock().external_programs();
        let page = self.state::<Programs>().page();
        let shown = |one: &ExternalProgram| one.placed || page.as_ref() == Some(&one.kind);
        let programs = programs.into_iter();
        programs
            .map(|one| {
                let shown = shown(&one);
                (one, shown)
            })
            .collect()
    }

    fn places(&self, kind: &WidgetKind) -> Places {
        Places {
            from: widgets_dir().join(kind.as_str()),
            copies: cache_dir(COPIES).join(kind.as_str()),
            data: data_dir(kind),
            log: log_file(kind),
        }
    }

    fn start(&self, job: Job, tell: Sender<Msg>) {
        launch::start(job, tell);
    }

    fn publish_state(&self, kind: &WidgetKind, state: State) {
        if self
            .state::<Shared>()
            .lock()
            .set_external_state(kind, state)
        {
            publish_snapshot_later(self);
        }
    }

    fn publish_data(&self, kind: &WidgetKind, revision: u32, data: Value) {
        publish_data(self, kind, revision, data);
    }

    fn forget_data(&self, kind: &WidgetKind) {
        self.state::<Programs>().forget(kind);
    }

    fn secrets(&self, kind: &WidgetKind, settings: &BTreeSet<String>) -> Option<Told> {
        secrets::told(self, kind, settings)
    }

    fn renew(&self, kind: &WidgetKind, one: Renewed) -> Option<Renewed> {
        secrets::renew(self, kind, one)
    }

    fn publish_live(&self, kind: &WidgetKind, live: LiveView) {
        // Kept first, as the data is.
        let programs = self.state::<Programs>();
        locked(&programs.live).insert(kind.clone(), live);
        show_accounts(self, kind);
    }
}

/// Starts the machine. Once, before the first look at the widgets.
pub fn start(app: &AppHandle) {
    let (tell, told) = channel();
    let (used, to_delete) = channel();
    let (change, changed) = channel();
    app.manage(Programs {
        tell: tell.clone(),
        data: Mutex::default(),
        live: Mutex::default(),
        page: Mutex::default(),
        vault: Vault::new(
            Windows(change),
            widget_secrets(),
            Left::new(cache_dir(LEFT)),
        ),
    });
    secrets::check(app, changed);
    let machine = Machine::new(app.clone(), tell, used);
    thread::spawn(move || {
        // Listed before anything starts, so that no copy of this run is among them.
        let old = copies(&cache_dir(COPIES));
        thread::spawn(move || machine.run(&told));
        sweep(old, &to_delete);
    });
}

/// The copies under `root`, one folder per widget.
fn copies(root: &Path) -> Vec<PathBuf> {
    let entries = |folder: &Path| fs::read_dir(folder).into_iter().flatten().flatten();
    entries(root)
        .flat_map(|widget| entries(&widget.path()).collect::<Vec<_>>())
        .map(|copy| copy.path())
        .collect()
}

/// Deletes the copies nothing runs from any more, `left` first. One still held, by an
/// antivirus for instance, is tried again later.
fn sweep(mut left: Vec<PathBuf>, used: &Receiver<PathBuf>) {
    loop {
        left.retain(|copy| folders::delete(copy).is_err());
        let next = if left.is_empty() {
            used.recv().ok()
        } else {
            match used.recv_timeout(SWEEP) {
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                next => next.ok(),
            }
        };
        let Some(copy) = next else {
            return;
        };
        left.push(copy);
    }
}

/// Has the machine look at the core again: something it follows may have changed.
pub fn look(app: &AppHandle) {
    // Not there yet while Berth starts; its first look comes after.
    if let Some(programs) = app.try_state::<Programs>() {
        programs.tell(Msg::Look);
    }
}

/// Ends every program, for a second and a half at most.
pub fn quit(app: &AppHandle) {
    let (done, gone) = channel();
    if let Some(programs) = app.try_state::<Programs>() {
        programs.tell(Msg::Quit(done));
        let _ = gone.recv_timeout(QUIT);
    }
}

/// Where the log of a widget's program is.
fn log_file(kind: &WidgetKind) -> PathBuf {
    cache_dir(LOGS).join(format!("{}.log", kind.as_str()))
}

/// Where a widget's program may keep files.
fn data_dir(kind: &WidgetKind) -> PathBuf {
    cache_dir(DATA).join(kind.as_str())
}

/// Keeps a widget's program from running, until it is dropped.
pub struct Held {
    tell: Sender<Msg>,
    kind: WidgetKind,
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.tell.send(Msg::Release(self.kind.clone()));
    }
}

/// Ends the program of `kind` and keeps it from starting. Blocks until it is gone; `None` when
/// it is not after 5 s.
pub fn hold(app: &AppHandle, kind: &WidgetKind) -> Option<Held> {
    let tell = app.state::<Programs>().tell.clone();
    let held = Held {
        tell: tell.clone(),
        kind: kind.clone(),
    };
    let (done, gone) = channel();
    tell.send(Msg::Hold(kind.clone(), done)).ok()?;
    gone.recv_timeout(HOLD).ok()?;
    Some(held)
}

/// Deletes what the program of a widget that was removed kept, its log and its copies. The
/// program is gone.
pub fn delete_kept(kind: &WidgetKind) {
    folders::delete_or_log(&cache_dir(COPIES).join(kind.as_str()));
    folders::delete_or_log(&data_dir(kind));
    folders::delete_or_log(&log_file(kind));
}

/// Gives `data` to the views of `kind`: its tiles, the one of the bar, and its page when it is open.
/// `revision` is that of the files its program came from.
fn publish_data(app: &AppHandle, kind: &WidgetKind, revision: u32, data: Value) {
    let programs = app.state::<Programs>();
    let (tiles, in_bar): (Vec<InstanceId>, bool) = {
        let shared = app.state::<Shared>();
        let core = shared.lock();
        let tiles = core.settings().instances.iter();
        let tiles = tiles.filter(|t| t.kind == *kind).map(|t| t.id).collect();
        (tiles, core.bar_view(kind).is_some())
    };
    let mut labels: Vec<_> = tiles.into_iter().map(windows::tile_label).collect();
    if programs.page().as_ref() == Some(kind) {
        labels.push(windows::SETTINGS_LABEL.to_owned());
    }
    if in_bar {
        labels.push(bar_host::LABEL.to_owned());
    }
    let payload = Data {
        widget: kind.as_str(),
        revision,
        data: &data,
    };
    // Kept first: a tile that opens meanwhile reads it, or hears it.
    locked(&programs.data).keep(kind, revision, data.clone());
    for label in labels {
        // `emit_to` a window that is not there tells nobody, without an error.
        if let Err(e) = app.emit_to(label.as_str(), DATA_EVENT, &payload) {
            crate::log::line(&format!("external widgets: data not sent: {e}"));
        }
    }
}

/// Gives the page of `kind`, when it is open, the lists and lines of its program and the names
/// of its accounts.
pub fn show_accounts(app: &AppHandle, kind: &WidgetKind) {
    let programs = app.state::<Programs>();
    if programs.page().as_ref() != Some(kind) {
        return;
    }
    let payload = LiveData {
        widget: kind.as_str(),
        live: &programs.live(kind),
    };
    if let Err(e) = app.emit_to(windows::SETTINGS_LABEL, LIVE_EVENT, &payload) {
        crate::log::line(&format!("external widgets: lists not sent: {e}"));
    }
}

impl Programs {
    fn tell(&self, msg: Msg) {
        // The machine lives as long as Berth.
        let _ = self.tell.send(msg);
    }

    /// The last data of the program of `kind`, if the person still agrees to it and its files
    /// are the same: `app` knows it before the programs do.
    pub fn data(&self, app: &AppHandle, kind: &WidgetKind) -> Option<Value> {
        let revision = app.state::<Shared>().lock().data_revision(kind)?;
        locked(&self.data).of(kind, revision)
    }

    /// The lists and lines of the program of `kind`, none when it does not run, and the names
    /// of its accounts.
    pub fn live(&self, kind: &WidgetKind) -> LiveView {
        let live = locked(&self.live).get(kind).cloned();
        LiveView {
            accounts: self.vault.accounts(kind),
            ..live.unwrap_or_default()
        }
    }

    /// Has the program of `kind` told its secrets again.
    pub fn secrets_changed(&self, kind: WidgetKind) {
        self.tell(Msg::Secrets(kind));
    }

    /// Tells the program of `kind` that the person signed out of the account `setting`.
    pub fn sign_out(&self, kind: WidgetKind, setting: String) {
        self.tell(Msg::SignOut(kind, setting));
    }

    /// Asks the program of `kind` for the sign-in `number` to the account `setting`, and waits
    /// for its reply, a minute at most.
    ///
    /// # Errors
    ///
    /// As [`Programs::action`].
    pub async fn sign_in(
        &self,
        kind: WidgetKind,
        setting: String,
        number: u64,
        typed: Typed,
    ) -> Result<Value, String> {
        let (asker, answer) = oneshot::channel();
        self.tell(Msg::SignIn {
            kind,
            setting,
            number,
            typed,
            asker,
        });
        answer.await.unwrap_or_else(|_| Err(NO_REPLY.into()))
    }

    fn forget(&self, kind: &WidgetKind) {
        locked(&self.data).forget(kind);
    }

    /// The widget whose page is open in the settings.
    pub fn page(&self) -> Option<WidgetKind> {
        locked(&self.page).kind.clone()
    }

    /// Has `turn` change the open page. A sign-in begun on the page that is left is given up.
    fn turn(&self, turn: impl FnOnce(&mut Page)) {
        let mut page = locked(&self.page);
        let former = page.kind.clone();
        turn(&mut page);
        if let Some(left) = former.filter(|left| page.kind.as_ref() != Some(left)) {
            self.vault.give_up(&left);
        }
    }

    /// Says whose page is open; its program runs as for a tile. Nobody's while the settings
    /// window is closed.
    pub fn set_page(&self, kind: Option<WidgetKind>) {
        self.turn(|page| page.shows(kind));
        self.tell(Msg::Look);
    }

    /// Says that the settings window opens, or closes.
    pub fn settings_window(&self, open: bool) {
        self.turn(|page| page.window(open));
        self.tell(Msg::Look);
    }

    /// Starts a program again, that gave up or waits to.
    pub fn retry(&self, kind: WidgetKind) {
        self.tell(Msg::Retry(kind));
    }

    /// Adds a line of Berth's own to the log of `kind`.
    pub fn note(&self, kind: WidgetKind, line: String) {
        self.tell(Msg::Note(kind, line));
    }

    /// Asks the program of `kind` for `name` on behalf of `from`, and waits for its reply, 10 s at most.
    ///
    /// # Errors
    ///
    /// The French line for the view: the program's own error, or that it did not answer.
    pub async fn action(
        &self,
        kind: WidgetKind,
        from: Origin,
        name: String,
        payload: Value,
    ) -> Result<Value, String> {
        if !action_fits(&name, &payload) {
            return Err("Cette demande est trop grande.".into());
        }
        let (asker, answer) = oneshot::channel();
        self.tell(Msg::Action {
            kind,
            from,
            name,
            payload,
            asker,
        });
        answer.await.unwrap_or_else(|_| Err(NO_REPLY.into()))
    }
}

/// Opens the log of a widget's program, made empty when it never wrote.
///
/// # Errors
///
/// The French line shown.
pub fn open_log(kind: &WidgetKind) -> Result<(), String> {
    let path = log_file(kind);
    let made = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| {
            let file = fs::OpenOptions::new().create(true).append(true).open(&path);
            file.map(drop)
        });
    made.and_then(|()| berth_shell::launch(&Launch::File(path.display().to_string())))
        .map_err(|e| {
            crate::log::line(&format!("external widgets: log of {kind:?}: {e}"));
            "Le journal n’a pas pu être ouvert.".into()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_said_after_the_window_closed_is_not_open() {
        let (mut page, kind) = (Page::default(), WidgetKind::parse("jeu"));
        page.window(true);
        page.shows(kind.clone());
        assert_eq!(page.kind, kind);
        page.window(false);
        assert_eq!(page.kind, None);
        page.shows(kind.clone());
        assert_eq!(page.kind, None);
        page.window(true);
        assert_eq!(page.kind, None, "the view says it again");
        page.shows(kind.clone());
        assert_eq!(page.kind, kind);
    }

    #[test]
    fn copies_left_by_a_former_run_are_found_and_deleted() {
        let root = tempfile::tempdir().unwrap();
        assert!(copies(&root.path().join("absent")).is_empty());
        for copy in ["jeu/1", "jeu/2", "autre/1"] {
            fs::create_dir_all(root.path().join(copy).join("bin")).unwrap();
        }
        let old = copies(root.path());
        assert_eq!(old.len(), 3);
        let (used, to_delete) = channel();
        let new = root.path().join("jeu").join("3");
        fs::create_dir(&new).unwrap();
        used.send(new).unwrap();
        drop(used);
        sweep(old, &to_delete);
        assert!(copies(root.path()).is_empty());
    }
}
