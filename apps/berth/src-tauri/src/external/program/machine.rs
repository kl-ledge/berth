//! The one thread that holds the life of every widget's program: it compares what the core
//! says with what runs, and carries out what [`Life`] decides.
//!
//! It sleeps until it is told something or a delay under way ends, however many widgets are
//! installed. Never does it wait for a program nor for the disk. To give a start up, it waits for Windows to
//! be done with it when it is under way ([`Gate`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use berth_core::core::ExternalProgram;
use berth_core::external::calls::NO_REPLY;
use berth_core::external::life::{Effect, Event, Life, State};
use berth_core::external::live::LiveView;
use berth_core::external::pace::Pace;
use berth_core::external::secret::{Secrets, Typed};
use berth_core::external::wire::{self, Origin, Unlogged};
use berth_core::external::{Access, Values};
use berth_core::layout::WidgetKind;
use serde_json::Value;

use super::gate::Gate;
use super::launch::{Asker, Failed, Job, Renewed, Running, Talk};
use super::locked;
use crate::external::folders;
use crate::external::vault::Told;

/// How long a program has to sign in.
const SIGN_IN: Duration = Duration::from_secs(60);

/// How long until Windows is asked again for secrets it did not give.
const RETRY: Duration = Duration::from_secs(10);

/// What the machine is told.
pub enum Msg {
    /// Something it looks at may have changed: the folders, the agreements, the settings, the
    /// tiles, the open page, or the data that waits.
    Look,
    /// A start is over, well or not.
    Launched {
        kind: WidgetKind,
        run: u64,
        result: Result<Running, Failed>,
    },
    /// A program that was launched is gone, with all it started.
    Exited {
        kind: WidgetKind,
        run: u64,
        /// The line that says that its launcher is not installed, when that is why.
        missing: Option<&'static str>,
    },
    /// The person asks a program for something, in a tile or in the bar.
    Action {
        kind: WidgetKind,
        from: Origin,
        name: String,
        payload: Value,
        asker: Asker,
    },
    /// Adds a line of Berth's own to the log of a widget, with a program or not.
    Note(WidgetKind, String),
    /// The person signs in to an account of a widget.
    SignIn {
        kind: WidgetKind,
        setting: String,
        /// As the vault gave it.
        number: u64,
        typed: Typed,
        asker: Asker,
    },
    /// The person signed out of an account of a widget.
    SignOut(WidgetKind, String),
    /// The person changed a secret of a widget.
    Secrets(WidgetKind),
    /// The person asks to start a program again.
    Retry(WidgetKind),
    /// Ends a program and keeps it from starting until [`Msg::Release`]; answers once it is
    /// gone.
    Hold(WidgetKind, Sender<()>),
    /// Lets it start again.
    Release(WidgetKind),
    /// Berth quits; answers once every program is gone.
    Quit(Sender<()>),
}

/// What the machine reads and changes around it: Berth, or a test's own.
pub trait World: Send + 'static {
    /// The installed widgets that have a program, and whether each is shown, by a tile or by
    /// its page.
    fn programs(&self) -> Vec<(ExternalProgram, bool)>;
    /// Where the program of `kind` lives.
    fn places(&self, kind: &WidgetKind) -> Places;
    /// Starts a program and has the machine told of it through `tell` ([`super::launch::start`]).
    fn start(&self, job: Job, tell: Sender<Msg>);
    /// Tells the views how the program of `kind` is.
    fn publish_state(&self, kind: &WidgetKind, state: State);
    /// Gives the views its data.
    fn publish_data(&self, kind: &WidgetKind, revision: u32, data: Value);
    /// Forgets the data it gave.
    fn forget_data(&self, kind: &WidgetKind);
    /// The secrets kept for `settings`, `None` when Windows refuses. Asked on the machine's
    /// thread: Windows answers at once, without the disk.
    fn secrets(&self, kind: &WidgetKind, settings: &BTreeSet<String>) -> Option<Told>;
    /// Keeps the secret that its program gives for an account, or signs out, if the person's
    /// agreement still stands. Gives it back when Windows refuses.
    fn renew(&self, kind: &WidgetKind, one: Renewed) -> Option<Renewed>;
    /// Gives its page in the settings the lists and lines of its program, all of them.
    fn publish_live(&self, kind: &WidgetKind, live: LiveView);
}

/// Folders and files of one widget's program.
pub struct Places {
    /// The widget's folder.
    pub from: PathBuf,
    /// The folder of its copies, one for each start.
    pub copies: PathBuf,
    /// Where it may keep files.
    pub data: PathBuf,
    /// Its log.
    pub log: PathBuf,
}

/// One widget that has, or had, a program.
struct One {
    life: Life,
    /// Of the last start.
    gate: Arc<Gate>,
    running: Option<Running>,
    talk: Arc<Talk>,
    pace: Pace,
    /// Of the lists and lines.
    live_pace: Pace,
    /// Of the secrets it gives.
    secret_pace: Pace,
    /// When to give Windows again those it refused.
    renew_again: Option<Instant>,
    /// Its settings that are a secret or an account.
    secrets: BTreeSet<String>,
    /// Whether the program does not know its settings or its secrets as they are.
    stale: bool,
    /// When to ask Windows for them again, after it refused.
    retry: Option<Instant>,
    /// What the core said last.
    wanted: bool,
    allowed: bool,
    revision: Option<u32>,
    access: Access,
    values: Values,
    /// Whether what it gives is of files that changed: the next program is not started yet.
    former: bool,
    /// How many ask that it does not run, and who waits for it to be gone.
    holds: u32,
    waiting: Vec<Sender<()>>,
}

impl One {
    fn new(log: PathBuf, machine: Sender<Msg>) -> Self {
        Self {
            life: Life::default(),
            gate: Arc::default(),
            running: None,
            talk: Arc::new(Talk::new(log, machine)),
            pace: Pace::default(),
            live_pace: Pace::default(),
            secret_pace: Pace::default(),
            renew_again: None,
            secrets: BTreeSet::new(),
            stale: false,
            retry: None,
            wanted: false,
            allowed: false,
            revision: None,
            access: Access::default(),
            values: Values::new(),
            former: false,
            holds: 0,
            waiting: Vec::new(),
        }
    }

    /// Whether a program runs and may be told something.
    fn listens(&self) -> bool {
        self.running.as_ref().is_some_and(|r| r.input.is_some())
    }

    /// The secrets the program gave, once they may be kept: as [`One::data`], but `last` once
    /// it is gone or ended, held for an update for instance, since a service may take only the
    /// newest from then on.
    fn renewed(&mut self, now: Instant, last: bool) -> Vec<Renewed> {
        let again = self.renew_again.is_some_and(|at| now < at);
        if !last && (!self.allowed || again || self.secret_pace.closed_until(now).is_some()) {
            return Vec::new();
        }
        self.renew_again = None;
        let renewed = locked(&self.talk.accounts).take();
        if !renewed.is_empty() {
            self.secret_pace.passed(now);
        }
        renewed
    }

    /// Has `one`, which Windows refused, wait to be given again.
    fn put_back(&mut self, one: Renewed, now: Instant) {
        locked(&self.talk.accounts).put_back(one);
        self.renew_again = Some(now + RETRY);
    }

    /// Has `world` keep what [`One::renewed`] gives; `false` when Windows refuses some of it.
    fn renew(&mut self, world: &impl World, kind: &WidgetKind, last: bool) -> bool {
        let now = Instant::now();
        let mut kept = true;
        for one in self.renewed(now, last) {
            if let Some(refused) = world.renew(kind, one) {
                self.put_back(refused, now);
                kept = false;
            }
        }
        kept
    }

    /// The secrets that `world` keeps, as [`Machine::told_secrets`] gives them.
    fn tell_secrets(&mut self, world: &impl World, kind: &WidgetKind) -> Option<Secrets> {
        // What Windows has is no longer good while it refuses a newer one.
        let kept = self.renew(world, kind, true);
        let told = kept.then(|| world.secrets(kind, &self.secrets)).flatten();
        let Some(told) = told else {
            (self.stale, self.retry) = (true, Some(Instant::now() + RETRY));
            return None;
        };
        let mut hidden = locked(&self.talk.hidden);
        let secrets = told.secrets.values();
        secrets.for_each(|secret| hidden.add(secret.expose()));
        locked(&self.talk.accounts).told(told.numbers);
        Some(told.secrets)
    }

    /// Whether the program is to be told its settings and secrets again at `now`.
    fn is_to_be_told(&self, now: Instant) -> bool {
        self.stale && self.retry.is_none_or(|at| now >= at)
    }

    /// Gives the program a line to read. One that lets too many pile up is ended: that is a
    /// failure like another.
    fn say(&self, line: Unlogged<String>) -> bool {
        let Some(running) = &self.running else {
            return false;
        };
        let Some(input) = &running.input else {
            return false;
        };
        let said = input.try_send(line).is_ok();
        if !said {
            let talk = self.talk.clone();
            thread::spawn(move || talk.note("ne lit plus ce que Berth écrit : arrêté"));
            let _ = running.program.kill();
        }
        said
    }

    /// The data that goes to the tiles at `now`, if any. What comes too fast waits, and only the
    /// last is kept; what came before the agreement was withdrawn, or the files changed, is dropped.
    fn data(&mut self, now: Instant) -> Option<Value> {
        let mut data = locked(&self.talk.data);
        if !self.allowed || self.former {
            *data = None;
        }
        if self.pace.closed_until(now).is_some() {
            return None;
        }
        let ready = data.take()?;
        self.pace.passed(now);
        Some(ready.into_inner())
    }

    /// The lists and lines that go to the settings at `now`, if they changed: as [`One::data`].
    fn live(&mut self, now: Instant) -> Option<LiveView> {
        if !self.allowed || self.live_pace.closed_until(now).is_some() {
            return None;
        }
        let view = locked(&self.talk.live).changed()?;
        self.live_pace.passed(now);
        Some(view)
    }

    /// Forgets the lists and lines; returns whether the settings may show some.
    fn forget_live(&mut self) -> bool {
        self.live_pace = Pace::default();
        locked(&self.talk.live).forget()
    }

    /// When there is something to do without being told, if ever.
    fn deadline(&self, now: Instant) -> Option<Instant> {
        let waits = locked(&self.talk.data).is_some();
        let data = waits.then(|| self.pace.closed_until(now).unwrap_or(now));
        let waits = self.allowed && locked(&self.talk.live).waits();
        let live = waits.then(|| self.live_pace.closed_until(now).unwrap_or(now));
        let waits = self.allowed && !locked(&self.talk.accounts).is_empty();
        let renewed = waits.then(|| {
            let pace = self.secret_pace.closed_until(now).unwrap_or(now);
            self.renew_again.map_or(pace, |again| again.max(pace))
        });
        let calls = locked(&self.talk.calls).deadline();
        let sign_ins = locked(&self.talk.sign_ins);
        let sign_ins = sign_ins.values().map(|one| one.until).min();
        let retry = self.retry.filter(|_| self.stale);
        let life = self.life.deadline();
        [life, calls, data, live, renewed, sign_ins, retry]
            .into_iter()
            .flatten()
            .min()
    }

    fn nobody_answers(&self) {
        for asker in locked(&self.talk.calls).all() {
            let _ = asker.send(Err(NO_REPLY.into()));
        }
    }
}

/// The next message, or none at `deadline`. Without one, it waits as long as it takes.
fn next(told: &Receiver<Msg>, deadline: Option<Instant>) -> Result<Msg, RecvTimeoutError> {
    match deadline {
        Some(at) => told.recv_timeout(at.saturating_duration_since(Instant::now())),
        None => told.recv().map_err(|_| RecvTimeoutError::Disconnected),
    }
}

/// The machine, on its thread.
pub struct Machine<W> {
    world: W,
    /// Given to the threads of each program, which answer through it.
    tell: Sender<Msg>,
    /// Takes the copies that nothing runs from any more.
    used: Sender<PathBuf>,
    ones: BTreeMap<WidgetKind, One>,
    quitting: Option<Sender<()>>,
}

impl<W: World> Machine<W> {
    pub fn new(world: W, tell: Sender<Msg>, used: Sender<PathBuf>) -> Self {
        Self {
            world,
            tell,
            used,
            ones: BTreeMap::new(),
            quitting: None,
        }
    }

    /// Runs until Berth ends.
    pub fn run(mut self, told: &Receiver<Msg>) {
        loop {
            let now = Instant::now();
            let deadlines = self.ones.values().filter_map(|one| one.deadline(now));
            match next(told, deadlines.min()) {
                Ok(msg) => self.take(msg),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            // The rest of what came at once, for one look.
            while let Ok(msg) = told.try_recv() {
                self.take(msg);
            }
            if self.quitting.is_none() {
                self.look();
            }
            self.tick();
            self.answer_those_who_wait();
        }
    }

    fn take(&mut self, msg: Msg) {
        match msg {
            Msg::Look => {}
            Msg::Launched { kind, run, result } => self.launched(&kind, run, result),
            Msg::Exited { kind, run, missing } => {
                if let Some(one) = self.ones.get_mut(&kind) {
                    if let Some(gone) = one.running.take() {
                        let _ = self.used.send(gone.folder);
                    }
                    one.nobody_answers();
                    one.renew(&self.world, &kind, true);
                    one.talk.forget_secrets();
                    if one.forget_live() {
                        self.world.publish_live(&kind, LiveView::default());
                    }
                    // All it wrote was read by now.
                    if one.talk.heard.swap(false, Ordering::Relaxed) {
                        self.happened(&kind, Event::Heard(run));
                    }
                }
                let event = match missing {
                    Some(line) => Event::FailedToStart(run, line.into()),
                    None => Event::Exited(run),
                };
                self.happened(&kind, event);
            }
            Msg::Action {
                kind,
                from,
                name,
                payload,
                asker,
            } => self.ask(&kind, asker, None, |id| {
                wire::action(id, &name, &payload, from)
            }),
            Msg::Note(kind, line) => {
                let talk = self.one(&kind).talk.clone();
                thread::spawn(move || talk.note(&line));
            }
            Msg::SignIn {
                kind,
                setting,
                number,
                typed,
                asker,
            } => self.ask(&kind, asker, Some((&setting, number, &typed)), |id| {
                wire::sign_in(id, &setting, &typed)
            }),
            Msg::SignOut(kind, setting) => {
                if let Some(one) = self.ones.get(&kind) {
                    one.say(wire::sign_out(&setting));
                }
            }
            Msg::Secrets(kind) => {
                if let Some(one) = self.ones.get_mut(&kind) {
                    (one.stale, one.retry) = (true, None);
                }
            }
            Msg::Retry(kind) => self.happened(&kind, Event::Retry),
            Msg::Hold(kind, done) => {
                let one = self.one(&kind);
                one.holds += 1;
                one.allowed = false;
                one.waiting.push(done);
                self.happened(&kind, Event::Forbidden);
            }
            Msg::Release(kind) => {
                let one = self.one(&kind);
                one.holds = one.holds.saturating_sub(1);
            }
            Msg::Quit(done) => {
                self.quitting = Some(done);
                // Nothing is told any more.
                self.ones.values_mut().for_each(|one| one.stale = false);
                self.all_happened(&Event::Quit);
            }
        }
    }

    fn one(&mut self, kind: &WidgetKind) -> &mut One {
        let new = || One::new(self.world.places(kind).log, self.tell.clone());
        self.ones.entry(kind.clone()).or_insert_with(new)
    }

    fn launched(&mut self, kind: &WidgetKind, run: u64, result: Result<Running, Failed>) {
        let event = match result {
            Ok(running) => {
                self.one(kind).running = Some(running);
                Event::Started(run)
            }
            Err(Failed::ForGood(line)) => Event::FailedToStart(run, line),
            Err(Failed::ThisTime) => Event::Exited(run),
        };
        let started = matches!(event, Event::Started(_));
        // Closes or kills it at once when it is no longer wanted.
        self.happened(kind, event);
        if started {
            let data = self.world.places(kind).data;
            // Without what Windows refuses for now, and without a number: whatever it says of
            // these accounts meanwhile is not kept.
            let secrets = self.told_secrets(kind).unwrap_or_else(|| {
                locked(&self.one(kind).talk.accounts).told(BTreeMap::new());
                Secrets::new()
            });
            let one = self.one(kind);
            one.say(wire::start(&one.values, &secrets, &data.to_string_lossy()));
        }
    }

    /// The secrets to tell the program of `kind`, which its log hides from now on; empty when
    /// it is not to be told anything. `None` when Windows refuses: it is asked again later.
    fn told_secrets(&mut self, kind: &WidgetKind) -> Option<Secrets> {
        let one = self.ones.get_mut(kind)?;
        (one.stale, one.retry) = (false, None);
        if !one.allowed || !one.listens() {
            return Some(Secrets::new());
        }
        one.tell_secrets(&self.world, kind)
    }

    /// Asks the program of `kind` what `line` says, on behalf of `asker`. A sign-in, with its
    /// account, its number and what was typed, has a minute.
    fn ask(
        &mut self,
        kind: &WidgetKind,
        asker: Asker,
        sign_in: Option<(&str, u64, &Typed)>,
        line: impl FnOnce(u64) -> Unlogged<String>,
    ) {
        let refused = |asker: Asker| {
            let _ = asker.send(Err(NO_REPLY.into()));
        };
        let one = self.ones.get(kind);
        let Some(one) = one.filter(|one| one.listens()) else {
            return refused(asker);
        };
        let now = Instant::now();
        let opened = match sign_in {
            Some(_) => locked(&one.talk.calls).open_for(asker, now, SIGN_IN),
            None => locked(&one.talk.calls).open(asker, now),
        };
        match opened {
            Ok(id) => {
                if let Some((setting, number, typed)) = sign_in {
                    // As long as it may be late.
                    let until = now + 2 * SIGN_IN;
                    one.talk.signs_in(id, setting, number, typed, until);
                }
                if !one.say(line(id)) {
                    let asker = locked(&one.talk.calls).close(id);
                    if let Some(asker) = asker {
                        refused(asker);
                    }
                }
            }
            Err(asker) => refused(asker),
        }
    }

    /// Compares what the core says with what it said last.
    fn look(&mut self) {
        let programs = self.world.programs();
        let mut changes = Vec::new();
        for (kind, one) in &mut self.ones {
            if !programs.iter().any(|(program, _)| program.kind == *kind) {
                changes.extend(one.gone().into_iter().map(|event| (kind.clone(), event)));
            }
        }
        for (program, shown) in programs {
            let kind = program.kind.clone();
            let events = self.one(&kind).follow(program, shown);
            changes.extend(events.into_iter().map(|event| (kind.clone(), event)));
        }
        for (kind, event) in changes {
            self.happened(&kind, event);
        }
        let now = Instant::now();
        let stale = self.ones.iter().filter(|(_, one)| one.is_to_be_told(now));
        let stale: Vec<_> = stale.map(|(kind, _)| kind.clone()).collect();
        for kind in stale {
            // One that does not run yet is told all of it as it starts.
            if let Some(secrets) = self.told_secrets(&kind) {
                let one = self.one(&kind);
                one.say(wire::settings(&one.values, &secrets));
            }
        }
    }

    fn all_happened(&mut self, event: &Event) {
        let kinds: Vec<_> = self.ones.keys().cloned().collect();
        for kind in kinds {
            self.happened(&kind, event.clone());
        }
    }

    /// Tells a life what happened, and does what it answers.
    fn happened(&mut self, kind: &WidgetKind, event: Event) {
        let forbidden = event == Event::Forbidden;
        let Some(one) = self.ones.get_mut(kind) else {
            return;
        };
        // Before the next program starts, maybe at once.
        if event == Event::FilesChanged {
            one.former = true;
            one.pace = Pace::default();
            self.world.forget_data(kind);
        }
        for effect in one.life.on(event, Instant::now()) {
            match effect {
                Effect::Start(run) => {
                    // The former one is gone, and all it wrote was read.
                    if std::mem::take(&mut one.former) {
                        *locked(&one.talk.data) = None;
                    }
                    one.gate = Arc::default();
                    let places = self.world.places(kind);
                    let job = Job {
                        kind: kind.clone(),
                        run,
                        agreed: one.access.clone(),
                        gate: one.gate.clone(),
                        from: places.from,
                        copy: places.copies.join(folders::new_token()),
                        data: places.data,
                        talk: one.talk.clone(),
                    };
                    self.world.start(job, self.tell.clone());
                }
                Effect::CloseInput => {
                    one.gate.withdraw();
                    if let Some(running) = &mut one.running {
                        running.input = None;
                    }
                }
                Effect::Kill => {
                    one.gate.withdraw();
                    if let Some(running) = &mut one.running {
                        running.input = None;
                        if let Err(e) = running.program.kill() {
                            crate::log::line(&format!("external widgets: {kind:?}: {e}"));
                        }
                    }
                }
                Effect::Publish(state) => self.world.publish_state(kind, state),
            }
        }
        if forbidden {
            one.nobody_answers();
            one.pace = Pace::default();
            *locked(&one.talk.data) = None;
            // Before an update, they are the ones the next program needs.
            one.renew(&self.world, kind, true);
            self.world.forget_data(kind);
            if one.forget_live() {
                self.world.publish_live(kind, LiveView::default());
            }
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        for (kind, one) in &mut self.ones {
            for asker in locked(&one.talk.calls).late(now) {
                let _ = asker.send(Err(NO_REPLY.into()));
            }
            locked(&one.talk.sign_ins).retain(|_, one| now < one.until);
            one.renew(&self.world, kind, false);
            if let Some((revision, data)) = one.revision.zip(one.data(now)) {
                self.world.publish_data(kind, revision, data);
            }
            if let Some(live) = one.live(now) {
                self.world.publish_live(kind, live);
            }
        }
        self.all_happened(&Event::Tick);
    }

    fn answer_those_who_wait(&mut self) {
        for one in self.ones.values_mut() {
            if one.life.is_over() {
                for done in one.waiting.drain(..) {
                    let _ = done.send(());
                }
            }
        }
        // One that is no longer installed and holds nothing.
        self.ones
            .retain(|_, one| one.revision.is_some() || one.holds > 0 || !one.life.is_over());
        if self.ones.values().all(|one| one.life.is_over()) {
            if let Some(done) = self.quitting.as_ref() {
                let _ = done.send(());
            }
        }
    }
}

impl One {
    /// What changed since the last look, now that the widget is as in `program`.
    fn follow(&mut self, program: ExternalProgram, shown: bool) -> Vec<Event> {
        let mut events = Vec::new();
        let allowed = program.allowed && self.holds == 0;
        let former = self.revision.replace(program.revision);
        let changed = former.is_some_and(|former| former != program.revision);
        let settled = std::mem::replace(&mut self.values, program.values);
        self.access = program.access;
        self.secrets = program.names.secrets.clone();
        locked(&self.talk.live).know(program.names);
        if allowed != self.allowed && !allowed {
            events.push(Event::Forbidden);
        }
        if changed {
            events.push(Event::FilesChanged);
        } else if former.is_some() && settled != self.values {
            self.stale = true;
        }
        if shown != self.wanted {
            events.push(if shown {
                Event::Wanted
            } else {
                Event::Unwanted
            });
        }
        if allowed != self.allowed && allowed {
            events.push(Event::Allowed);
        }
        (self.allowed, self.wanted) = (allowed, shown);
        events
    }

    /// What changed now that the widget is not installed, or in error.
    fn gone(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        self.revision = None;
        if std::mem::take(&mut self.allowed) {
            events.push(Event::Forbidden);
        }
        if std::mem::take(&mut self.wanted) {
            events.push(Event::Unwanted);
        }
        events
    }
}

#[cfg(test)]
mod tests;
