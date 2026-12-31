//! Starts one program from a fresh copy, and the threads that wait for it and move what is
//! said to and by it.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use berth_core::external::calls::Calls;
use berth_core::external::live::Live;
use berth_core::external::secret::{BadSecret, Hidden, Secret, SignedIn, Typed};
use berth_core::external::wire::{FromProgram, Line, LineReader, Unlogged};
use berth_core::external::{Access, Launcher};
use berth_core::layout::WidgetKind;
use berth_shell::{find_on_path, is_elevated, local_date_time, powershell, Program};
use serde_json::Value;
use tokio::sync::oneshot;

use super::copy::{self, Refused};
use super::gate::Gate;
use super::locked;
use super::log::{Log, TextLines};
use super::machine::Msg;
use crate::external::folders;

const AS_ADMINISTRATOR: &str = "Berth est lancé en administrateur : ce programme ne démarre pas.";
const NOT_AGREED: &str = "Ce widget attend votre accord.";
const TOO_LARGE: &str = "Le dossier de ce widget dépasse 100 Mio.";

/// Lines that wait for a program to read them. One that lets more pile up is ended.
const QUEUE: usize = 64;

/// Longest error of a program that is shown, in characters.
const MAX_ERROR: usize = 300;

/// How long what was typed stays hidden after the answer.
const STILL_HIDDEN: Duration = Duration::from_secs(10);

/// One look of the waiting thread; the next follows at once.
const LONG_WAIT: Duration = Duration::from_secs(3600);

/// Whom to give the result of an action.
pub type Asker = oneshot::Sender<Result<Value, String>>;

/// A secret that the program gave for an account, `None` for one the service refused.
pub struct Renewed {
    /// The account's setting.
    pub setting: String,
    /// The number of the sign-in it belongs to, as the vault gave it.
    pub number: u64,
    /// The secret.
    pub secret: Option<Secret>,
}

/// The accounts as the program knows them, and what it gave for them.
#[derive(Default)]
pub struct Accounts {
    /// The number of the sign-in whose secret it has, by setting.
    numbers: BTreeMap<String, u64>,
    /// The last it gave for each, until the machine takes them.
    renewed: BTreeMap<String, Renewed>,
}

impl Accounts {
    /// The program is told its secrets, those of the sign-ins `numbers`.
    pub fn told(&mut self, numbers: BTreeMap<String, u64>) {
        self.numbers = numbers;
    }

    /// The program answered the sign-in `number`. What it gave before for that account was
    /// another sign-in's.
    fn signed_in(&mut self, setting: String, number: u64) {
        self.renewed.remove(&setting);
        self.numbers.insert(setting, number);
    }

    /// What the program gave since last taken.
    pub fn take(&mut self) -> Vec<Renewed> {
        std::mem::take(&mut self.renewed).into_values().collect()
    }

    /// Has one that could not be kept wait again, unless a newer came.
    pub fn put_back(&mut self, one: Renewed) {
        self.renewed.entry(one.setting.clone()).or_insert(one);
    }

    /// Whether nothing waits to be taken.
    pub fn is_empty(&self) -> bool {
        self.renewed.is_empty()
    }
}

/// A sign-in that the program was asked for.
pub struct SignIn {
    setting: String,
    number: u64,
    /// What the person typed, hidden until then: the error output is read beside the answers,
    /// and may come after.
    typed: Hidden,
    /// When it is forgotten.
    pub until: Instant,
}

/// What the threads of a widget's program leave for the machine. It takes it at its own pace,
/// so that a program that floods its output holds up nobody, and fills no memory.
pub struct Talk {
    /// The last data, until the machine takes it.
    pub data: Mutex<Option<Unlogged<Value>>>,
    /// The last lists and lines for the settings page.
    pub live: Mutex<Live>,
    /// Its accounts, and the secrets it gives for them.
    pub accounts: Mutex<Accounts>,
    /// The secrets that the program under way knows, which its log does not show.
    pub hidden: Mutex<Hidden>,
    /// The sign-ins it was asked for, by the number of the call.
    pub sign_ins: Mutex<BTreeMap<u64, SignIn>>,
    /// Whether the program under way wrote a line that was understood.
    pub heard: AtomicBool,
    /// The actions that wait for a reply.
    pub calls: Mutex<Calls<Asker>>,
    log: Mutex<Log>,
    machine: Sender<Msg>,
}

impl Talk {
    /// Nothing said yet; the log is at `log`. `machine` is woken for the first data that waits,
    /// not for the next ones.
    pub fn new(log: PathBuf, machine: Sender<Msg>) -> Self {
        Self {
            data: Mutex::default(),
            live: Mutex::default(),
            accounts: Mutex::default(),
            hidden: Mutex::default(),
            sign_ins: Mutex::default(),
            heard: AtomicBool::new(false),
            calls: Mutex::default(),
            log: Mutex::new(Log::new(log)),
            machine,
        }
    }

    /// Adds a line of Berth's own to the widget's log.
    pub fn note(&self, line: &str) {
        locked(&self.log).note(line, &local_date_time());
    }

    /// `text`, which the program wrote, without the secrets it knows.
    fn masked(&self, text: &str) -> String {
        let text = locked(&self.hidden).mask(text);
        let sign_ins = locked(&self.sign_ins);
        sign_ins
            .values()
            .fold(text, |text, one| one.typed.mask(&text))
    }

    /// The program is asked, by the call `id`, for the sign-in `number` to the account
    /// `setting`: what is `typed` is hidden until `until`.
    pub fn signs_in(&self, id: u64, setting: &str, number: u64, typed: &Typed, until: Instant) {
        let mut hidden = Hidden::default();
        typed.expose().for_each(|(_, text)| hidden.add(text));
        let one = SignIn {
            setting: setting.to_owned(),
            number,
            typed: hidden,
            until,
        };
        locked(&self.sign_ins).insert(id, one);
    }

    /// Takes in what the program answers to the sign-in of the call `id`, if it is one. The
    /// secret is hidden before anyone keeps it, and even if nobody does. Returns the account
    /// and the number of the sign-in that worked.
    fn answered(&self, id: u64, result: Result<&Value, &String>) -> Option<(String, u64)> {
        let mut sign_ins = locked(&self.sign_ins);
        let one = sign_ins.get_mut(&id)?;
        one.until = Instant::now() + STILL_HIDDEN;
        let answer = result.ok()?;
        if let Some(secret) = answer.get("secret").and_then(Value::as_str) {
            locked(&self.hidden).add(secret);
        }
        SignedIn::read(answer).ok()?;
        Some((one.setting.clone(), one.number))
    }

    /// Forgets what this run was told.
    pub fn forget_secrets(&self) {
        locked(&self.hidden).clear();
        locked(&self.sign_ins).clear();
    }

    /// Adds a line that the program caused, unless it causes too many.
    fn log(&self, line: &str) {
        let line = &self.masked(line);
        locked(&self.log).write(line, &local_date_time(), Instant::now());
    }

    /// Has `fill` change what the settings page shows, and wakes the machine when something
    /// waits for it from now on.
    fn fill<T>(&self, fill: impl FnOnce(&mut Live) -> T) -> T {
        let mut live = locked(&self.live);
        let waited = live.waits();
        let result = fill(&mut live);
        if live.waits() && !waited {
            let _ = self.machine.send(Msg::Look);
        }
        result
    }

    fn renew(&self, setting: String, value: Result<Option<Secret>, BadSecret>) {
        // A name that is not in `widget.json` could be anything, the secret included.
        if !locked(&self.live).is_account(&setting) {
            self.log("secret pour un compte inconnu, refusé");
            return;
        }
        let Ok(secret) = value else {
            self.log(&format!(
                "secret de « {setting} » refusé : vide ou trop long"
            ));
            return;
        };
        if let Some(secret) = &secret {
            locked(&self.hidden).add(secret.expose());
        }
        let mut accounts = locked(&self.accounts);
        let Some(&number) = accounts.numbers.get(&setting) else {
            drop(accounts);
            self.log(&format!(
                "secret de « {setting} » refusé : compte déconnecté"
            ));
            return;
        };
        let first = accounts.is_empty();
        let one = Renewed {
            setting: setting.clone(),
            number,
            secret,
        };
        accounts.renewed.insert(setting, one);
        if first {
            let _ = self.machine.send(Msg::Look);
        }
    }

    /// Takes in a line that the program wrote.
    pub fn take(&self, line: Line) {
        let message = match line {
            Line::Message(message) => message,
            Line::Bad { bytes } => {
                self.log(&format!("ligne non comprise ({bytes} octets)"));
                return;
            }
        };
        self.heard.store(true, Ordering::Relaxed);
        match message {
            FromProgram::Data(data) => {
                let first = locked(&self.data).replace(data).is_none();
                if first {
                    let _ = self.machine.send(Msg::Look);
                }
            }
            FromProgram::Options(lists) => {
                let refused = self.fill(|live| live.options(lists.into_inner()));
                for name in refused {
                    // A name of `widget.json`, not of the program's choosing.
                    self.log(&format!("liste « {name} » refusée"));
                }
            }
            FromProgram::Info(lines) => self.fill(|live| live.info(lines.into_inner())),
            FromProgram::Secret { setting, value } => self.renew(setting, value),
            FromProgram::Reply { id, result } => {
                let result = result
                    .map(Unlogged::into_inner)
                    .map_err(Unlogged::into_inner);
                let signed_in = self.answered(id, result.as_ref());
                // A late reply, or one that nobody asked for, has no one to go to.
                let asker = locked(&self.calls).close(id);
                if let Some(asker) = asker {
                    if let Some((setting, number)) = signed_in {
                        locked(&self.accounts).signed_in(setting, number);
                    }
                    let result = result
                        .map_err(|e| self.masked(&e))
                        .map_err(|e| e.chars().take(MAX_ERROR).collect());
                    let _ = asker.send(result);
                }
            }
        }
    }
}

/// A program under way, as the machine holds it.
pub struct Running {
    /// The program; its waiting thread holds it too.
    pub program: Arc<Program>,
    /// What it reads; dropped to ask it to end.
    pub input: Option<SyncSender<Unlogged<String>>>,
    /// The copy it runs from.
    pub folder: PathBuf,
}

/// Why a program did not start.
pub enum Failed {
    /// Trying again would not change it: the French line.
    ForGood(String),
    /// The disk or Windows refused this once, or the start was given up meanwhile.
    ThisTime,
}

/// What to start.
pub struct Job {
    /// The widget.
    pub kind: WidgetKind,
    /// The number of this start.
    pub run: u64,
    /// What the person agreed to.
    pub agreed: Access,
    /// Closed when it must not start after all.
    pub gate: Arc<Gate>,
    /// The widget's folder.
    pub from: PathBuf,
    /// Where it is copied and runs from; nothing is there yet.
    pub copy: PathBuf,
    /// Where it may keep files, made when absent.
    pub data: PathBuf,
    /// Where its threads leave what they hear.
    pub talk: Arc<Talk>,
}

/// Starts a program on a thread of its own, since its copy may be long, and tells the machine
/// through `tell`: [`Msg::Launched`], then [`Msg::Exited`] if it ran.
pub fn start(job: Job, tell: Sender<Msg>) {
    follow(job, launch_unelevated, &tell);
}

fn launch_unelevated(job: &Job) -> Result<(Running, Started), Failed> {
    // Not known is taken for yes: a program must not get these rights unseen.
    if is_elevated().unwrap_or(true) {
        return Err(Failed::ForGood(AS_ADMINISTRATOR.into()));
    }
    launch(job)
}

/// Starts `job` with `launch` on a thread of its own, and tells the machine as [`start`] does.
pub(super) fn follow(
    job: Job,
    launch: impl FnOnce(&Job) -> Result<(Running, Started), Failed> + Send + 'static,
    tell: &Sender<Msg>,
) {
    let tell = tell.clone();
    thread::spawn(move || {
        let (result, started) = match launch(&job) {
            Ok((running, started)) => (Ok(running), Some(started)),
            Err(failed) => (Err(failed), None),
        };
        let (kind, run) = (job.kind.clone(), job.run);
        let _ = tell.send(Msg::Launched { kind, run, result });
        // Only then: one that ends at once would be gone before the machine knows of it.
        if let Some(started) = started {
            let (kind, missing) = (job.kind, started.wait(&job.talk));
            let _ = tell.send(Msg::Exited { kind, run, missing });
        }
    });
}

/// A program that was started, until it is gone.
pub(super) struct Started {
    program: Arc<Program>,
    launcher: Launcher,
    /// The name of the file that was started.
    exe: String,
    readers: [thread::JoinHandle<()>; 2],
}

impl Started {
    /// Waits until nothing is left of it and all it wrote was read. Returns the line that says
    /// that its launcher is not installed, when that is why it ended.
    fn wait(self, talk: &Talk) -> Option<&'static str> {
        let code = wait(&self.program, talk);
        // Nothing of it is left, so its pipes end.
        for reader in self.readers {
            let _ = reader.join();
        }
        // The machine reads it after, once it is told that the program is gone.
        let spoke = talk.heard.load(Ordering::Relaxed);
        self.launcher.missing(&self.exe, code?, spoke)
    }
}

pub(super) fn launch(job: &Job) -> Result<(Running, Started), Failed> {
    let (id, folder) = (job.kind.as_str(), &job.copy);
    let copied = copy::make(&job.from, folder, id, &job.agreed, &job.gate);
    let program = copied.map_err(|e| match e {
        Refused::NotAgreed => Failed::ForGood(NOT_AGREED.into()),
        Refused::TooLarge => Failed::ForGood(TOO_LARGE.into()),
        Refused::Widget(line) => Failed::ForGood(line),
        Refused::Withdrawn => Failed::ThisTime,
        Refused::Disk(e) => {
            job.talk.note(&format!("copie impossible : {e}"));
            Failed::ThisTime
        }
    })?;
    // A program that cannot write there says so itself.
    let _ = std::fs::create_dir_all(&job.data);
    let script: PathBuf = program
        .path
        .split('/')
        .fold(folder.clone(), |p, n| p.join(n));
    let mut name = String::new();
    let started = executable(program.launcher, &script).and_then(|exe| {
        name = exe.file_name().unwrap_or_default().to_string_lossy().into();
        let arguments = program.launcher.arguments(&script.to_string_lossy());
        let arguments: Vec<_> = arguments.into_iter().map(Into::into).collect();
        let start = || Program::start(&exe, &arguments, folder);
        let started = job.gate.pass(start).ok_or(Failed::ThisTime)?;
        started.map_err(|e| {
            job.talk.note(&format!("démarrage impossible : {e}"));
            Failed::ThisTime
        })
    });
    let (program_run, pipes) = match started {
        Ok(started) => started,
        Err(failed) => {
            folders::delete_or_log(folder);
            return Err(failed);
        }
    };
    job.talk.note("démarré");
    let running = Arc::new(program_run);
    let (input, lines) = sync_channel(QUEUE);
    thread::spawn(move || write(pipes.input, &lines));
    let (output, errors) = (job.talk.clone(), job.talk.clone());
    let readers = [
        thread::spawn(move || {
            let mut reader = LineReader::default();
            read(pipes.output, |bytes| {
                reader.push(bytes).into_iter().for_each(|l| output.take(l));
            });
        }),
        thread::spawn(move || {
            let mut reader = TextLines::default();
            read(pipes.errors, |bytes| {
                reader.push(bytes).iter().for_each(|l| errors.log(l));
            });
            reader.rest().iter().for_each(|l| errors.log(l));
        }),
    ];
    let started = Started {
        program: running.clone(),
        launcher: program.launcher,
        exe: name,
        readers,
    };
    let running = Running {
        program: running,
        input: Some(input),
        folder: folder.clone(),
    };
    Ok((running, started))
}

/// The program that runs `script`: itself, or what its launcher is.
fn executable(launcher: Launcher, script: &std::path::Path) -> Result<PathBuf, Failed> {
    match launcher {
        Launcher::Direct => Ok(script.to_owned()),
        Launcher::PowerShell => Ok(powershell()),
        Launcher::Node | Launcher::Python => launcher
            .files()
            .iter()
            .find_map(|file| find_on_path(file))
            .ok_or_else(|| Failed::ForGood(launcher.absent().into())),
    }
}

/// Waits for the program to end, and returns its exit code when Windows tells it.
fn wait(program: &Program, talk: &Talk) -> Option<u32> {
    loop {
        match program.wait(LONG_WAIT) {
            Ok(None) => {}
            Ok(Some(code)) => {
                talk.note(&format!("arrêté (code {code})"));
                return Some(code);
            }
            Err(e) => {
                talk.note(&format!("arrêté, Berth ne peut plus le suivre : {e}"));
                let _ = program.kill();
                return None;
            }
        }
    }
}

/// Writes each line, until there are no more or the program is gone.
fn write(mut input: std::fs::File, lines: &Receiver<Unlogged<String>>) {
    for line in lines {
        if input.write_all(line.into_inner().as_bytes()).is_err() {
            return;
        }
    }
}

fn read(mut pipe: std::fs::File, mut take: impl FnMut(&[u8])) {
    let mut chunk = vec![0; 64 * 1024];
    // An error is the end too: a pipe whose writer is gone gives one.
    while let Ok(bytes @ 1..) = pipe.read(&mut chunk) {
        take(&chunk[..bytes]);
    }
}

#[cfg(test)]
mod tests;
