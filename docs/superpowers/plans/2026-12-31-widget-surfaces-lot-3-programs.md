# Widget Surfaces, Lot 3 (Programs, Consent and Secrets) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement your tasks. Steps use checkbox (`- [ ]`) syntax for tracking. The coordinator (Pim) gives each task through `ledge task`; do only the tasks given to you.

**Goal:** An installed widget can run a program the person agreed to, get its data and answers, and use a place, a key or an account, without a password ever reaching the disk or a log.

**Architecture:** `berth-core` holds the rules without Windows: the manifest, what an agreement covers, the messages, and the life of a program as a state machine. `berth-shell` starts a process inside a Windows job that dies with Berth. The app copies the folder, runs the machine on one thread per widget, and passes data to that widget's tiles alone. Secrets live in the Windows Credential Manager only.

**Tech Stack:** Rust, Tauri 2, WebView2, React, Vitest. No new crate; new features of `windows`: `Win32_System_JobObjects`, `Win32_System_Pipes`.

**Spec:** `docs/superpowers/specs/2026-12-31-widget-surfaces-design.md`, § 3, § 4 and « Compatibilité »; `docs/superpowers/specs/2026-12-30-external-widgets-design.md`, « Depuis un programme » and « L'accord ». The first wins where they differ. Mockups, the reference for layout and copy: `docs/mockups/berth-widget-page.html` and `berth-external-widgets.html`.

## Three parts, each delivered alone

| Part | Brings | Done when |
|---|---|---|
| A (tasks 1 to 6) | `program`, the agreement, data and actions | the PowerShell example works; no program outlives Berth, killed or not |
| B (tasks 7, 8) | `place`, `optionsFrom`, `info` | the example shows a list and a line its program sends; no place leaves before the agreement |
| C (tasks 9 to 11) | `secret`, `account` | the example signs in to a fake account; the search for its password on the disk finds nothing |

`format` is 4 for all three. A Berth that has only part A refuses a `secret` by its name (« secret » demande une version plus récente de Berth.), so no part has to wait for the next.

## Global Constraints

- Start from a branch that has lot 2. `web` and `bar` stay refused.
- **Nothing starts without an agreement**, checked by Rust at each start, never by a view alone. The question only opens after a click, in the settings window.
- **Every process is in a job before its first instruction.** The job kills on close, allows no breakaway, and Berth holds its only handle, not inheritable.
- **A program runs from a copy**, never from the person's folder.
- **A secret is only in the Credential Manager and in memory.** Never in `settings.json`, the snapshot, an event, an error, a log or a command line. Its Rust type has no `Serialize`, and its `Debug` writes `Secret(…)`.
- What Berth sends to a program is never logged, nor are the lines it answers.
- If Berth was started as administrator (`TokenElevationTypeFull`), no program starts: « Berth est lancé en administrateur : ce programme ne démarre pas. »
- A widget of format 1 to 3 works unchanged. A widget's program can neither block Berth, another widget, nor the main thread.
- `berth-core`: no Windows, no Tauri. `unsafe` and Win32 only in `berth-shell`. A command validates, calls, returns.
- French on screen, English in code. Commits: Conventional Commits, no scope, ending with the `Co-Authored-By` line your session gives you. No push, merge or release. No company name, host or e-mail.

## What this does not protect from

An agreed program can do all the person can do: read their files, use the network, or ask Windows to start something later (a scheduled task). The agreement says so. The job stops what the program starts itself. Write both in the ADR; do not claim more on screen.

## Review Focus

- Berth is killed while the program is starting, or while it has started another one: both are gone within 2 s (tasks 2, 6).
- The files change between the agreement and the start: the declaration of the **copy** is the one compared, and it runs only if it was agreed to (tasks 1, 4).
- A program writes without end, never reads, or never ends its line: Berth keeps a bounded memory and other widgets go on (tasks 3, 4).
- The program prints its password on its error output: the log shows `•••` (task 9).
- The person signs in, then closes the page or uninstalls the widget before the answer: no secret is kept (tasks 9, 10).

## Corrections after review (they win over the tasks below)

- **Task 1, forgetting:** an agreement is also forgotten as soon as the widget's folder is gone, and when a `.zip` installs an id that was not installed. Its keys and accounts go with it, so another widget does not receive them. Only when the folder is really absent, not when the disk could not be read.
- **Task 2, the job:** the process is created inside its job with `PROC_THREAD_ATTRIBUTE_JOB_LIST`, beside the handle list. It is neither suspended nor assigned afterwards: Berth killed between the two would leave it for ever.
- **Task 2, elevation:** a program is refused only when `TokenElevationType` is `TokenElevationTypeFull`, Berth started as administrator on purpose. With UAC off, as on GitHub's runners, it runs. Checked once on the runner.
- **Task 3, failing to start:** `FailedToStart(message)` gives `Stopped` with that message at once. Only `Retry`, `FilesChanged` or a new agreement leaves it. Python's exit code 9009 (absent, or the Microsoft Store's stand-in) is such a failure, not one to try again.
- **Task 3, one at a time:** a new process starts only once the former is gone, whatever the reason: `Forbidden` then `Allowed`, `Unwanted` then `Wanted`, `Retry`, `FilesChanged`. `Started`, `Heard`, `Exited` and `FailedToStart` carry the number of their start; an event of a former start is dropped.
- **Task 3, answers:** a reply is an opaque type whose `Debug` writes its size only, turned into a `Value` for an action or a `Secret` for a sign-in. The lines that `start` and `settings` return are of such a type too.
- **Task 2, inherited pipes:** the inheritable ends are closed right after the creation, under a lock shared with Berth's other process launches (`sources/ledge/link.rs` starts `wsl.exe`, `guard/mod.rs` starts the guard, which lives as long as Berth); the lock lives in `berth-shell`: otherwise another child could hold a widget's pipe open.
- **Tasks 3 and 4, a child left behind:** when the main process ends alone, the rest of its job is killed before the end of the reads is awaited.
- **Tasks 4 and 5, whose data:** `external-data` and `external-live` are heard with `listenHere` only (a plain `listen()` hears events sent to other windows), carry the widget's id, and are dropped when it is not the listener's. Tested with two widgets that each run a program.
- **Tasks 4 and 5, the preview's data:** the settings window has its own command, `external_page_data()`, for the widget whose page Rust knows to be open, and receives that widget's `external-data`.
- **Task 4, `external_page`:** Rust itself sets it back to `None` when the settings window is hidden or reloaded.
- **Task 4, PowerShell:** try early on Windows that a script reads its input line by line, in UTF-8, in the chosen form (`-File` or `-Command`).
- **Task 9, the account's label:** it goes in `external_live`, for the settings only, not in the snapshot. Test that Windows gives the credential's user name back.
- **Task 9, the log:** the ADR says that a transformed secret (base64, URL, JSON) is not masked. A secret under 4 characters is not masked either. A program answering a secret over 2,560 bytes gets a message of its own, without the value.
- **Tasks 9 to 11, WebView2:** `general_autofill_enabled(false)` on every window, since the setting belongs to the shared profile. The trial searches the disk for the e-mail and the key too, not only the password.
- **What this does not protect from:** WMI (`Win32_Process.Create`) joins the scheduled task. A folder replaced while Berth is closed, or between two looks, is never seen absent: its agreement stays, as long as it declares the same access.

## What is refused, and what is said

| Case | Line shown |
|---|---|
| `format` 5 or more | Ce widget demande une version plus récente de Berth. |
| `program`, or a type or field of this lot, below format 4 | widget.json : « x » demande « "format": 4 ». |
| `program` is not a plain path in the folder ending in `.exe`, `.ps1`, `.js`, `.mjs` or `.py` | widget.json : « program » n’est pas valide. |
| the file is not there | jeu.exe est absent. |
| `optionsFrom`, `info`, `secret` or `account` without `program` | widget.json : réglage « x » : « type » n’est pas valide. (« optionsFrom » for a choice) |
| `node`, or `py` and `python`, not found | Node.js n’est pas installé sur ce PC. / Python n’est pas installé sur ce PC. |
| five failures in a row | Le programme de ce widget s’est arrêté. |
| no agreement | Ce widget attend votre accord. |

## Who does what, and in which order

| Task | Owner | Needs |
|---|---|---|
| 1, 2, 3 | Dev-Rust | independent of each other |
| 4 | Dev-Rust | 1, 2, 3 |
| 5 | Dev-Vues | 1's and 4's interfaces |
| 6 | Dev-Rust | 4, 5; Pim runs the trial |
| 7, 9 | Dev-Rust | 6; 9 also needs 7 |
| 8, 10 | Dev-Vues | 7; 9 |
| 11 | Dev-Rust, guide by Dev-Vues | everything |

---

## Part A: a program, with an agreement

### Task 1: The manifest and what an agreement covers

**Files:**
- Create: `crates/berth-core/src/external/{consent.rs,program.rs}`
- Modify: `external/{manifest.rs,mod.rs}`, `core/external.rs`, `snapshot.rs`, `settings/{schema.rs,migrate.rs}`, `lib.rs` (`SETTINGS_VERSION`, next number), `packages/widgets/src/{snapshot.ts,externalGuards.ts}`

**Interfaces:**
- Produces:
  - `struct Program { path: String, launcher: Launcher }`, `enum Launcher { Direct, PowerShell, Node, Python }`; `Manifest.program: Option<Program>`
  - `ManifestError::NeedsFormat { field: &'static str, format: u64 }`, replacing lot 2's
  - `struct Access { program: Option<String>, settings: BTreeSet<String> }`, `Serialize + Deserialize`. `settings` holds `"place:lieu"`, `"secret:cle"`, `"account:compte:email,password"`
  - `Access::of(&Manifest) -> Option<Access>`: `None` when nothing has to be asked (no program and no `place`)
  - `Access::covers(&self, wanted: &Access) -> bool`: same program, and every wanted setting already granted
  - `Settings.external_access: BTreeMap<String, Access>`
  - `Core::allow_external(&mut self, kind: &WidgetKind, seen: &Access) -> Result<(), Refusal>`: `BadValue` when `seen` is no longer what the widget asks; `Core::forbid_external(&mut self, kind: &WidgetKind)`; `Core::is_allowed(&self, kind: &WidgetKind) -> bool`
  - `ExternalView.access: Option<Access>`, `ExternalView.allowed: bool` (`true` when nothing is asked)

- [ ] **Step 1: Write the failing tests:**
  - the table's manifest lines, word for word; `..\\a.exe`, `C:\\a.exe`, `a.bat`, `a.exe:x`, `con.exe` and a name with a final dot are refused; `outils/a.ps1` is accepted;
  - an agreement stands when a setting is removed or only labels change; it falls when the program's name, a `place`, a `secret`, an `account` or one more `field` changes;
  - `allow_external` with an old `seen` changes nothing; uninstalling forgets the agreement; a folder in error is not allowed;
  - a settings file of the version before opens with no agreement and nothing else changed.
- [ ] **Step 2: Run** `cargo test -p berth-core`. Expected: FAIL to compile. **Step 3: Implement.** In part A, `check_supported` still refuses `place`, `secret`, `account`, `info` and `optionsFrom` by name.
- [ ] **Step 4: Run** `cargo test -p berth-core`, clippy, fmt, Vitest and `tsc`. Expected: PASS. **Commit** `feat: record what a widget was allowed to do`.

### Task 2: A process that cannot outlive Berth

**Files:**
- Create: `crates/berth-shell/src/program.rs`, `crates/berth-shell/src/program/tests.rs`
- Modify: `crates/berth-shell/{Cargo.toml,src/lib.rs,README.md}`

**Interfaces:**
- Produces:
  - `Program::start(exe: &Path, args: &[OsString], folder: &Path) -> io::Result<(Program, Pipes)>`, with `Pipes { input: File, output: File, errors: File }`
  - `Program::wait(&self, limit: Duration) -> io::Result<Option<u32>>` (its exit code), `Program::kill(&self)` (the whole job); dropping it kills the job
  - `find_on_path(name: &str) -> Option<PathBuf>`: absolute folders of `PATH` only, never the current one
  - `powershell() -> PathBuf`: under the system folder, not through `PATH`
  - `is_elevated() -> io::Result<bool>`

- [ ] **Step 1: Write the failing tests** (Windows):
  - a child that starts a grandchild: both end when `Program` is dropped, and on `kill`;
  - a helper process holds a `Program` and is ended by `TerminateProcess`: child and grandchild are gone within 2 s;
  - a child asking for `CREATE_BREAKAWAY_FROM_JOB` is refused or stays in the job;
  - the child inherits its three pipes and nothing else (an inheritable handle opened by the test is not valid in it);
  - no window appears; the folder is its current one; arguments with spaces, quotes and a final backslash arrive whole.
- [ ] **Step 2: Implement** with `CreateProcessW`: `CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT`, `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` and `PROC_THREAD_ATTRIBUTE_JOB_LIST`.
- [ ] **Step 3: Pim runs** `cargo test -p berth-shell` on Windows. Expected: PASS. **Commit** `feat: start a program that dies with berth`.

### Task 3: The messages and the life of a program

**Files:**
- Create: `crates/berth-core/src/external/{wire.rs,life.rs}` and their tests

**Interfaces:**
- Produces:
  - `wire::LineReader::push(&mut self, bytes: &[u8]) -> Vec<Line>`, `enum Line { Message(FromProgram), Bad { bytes: usize } }`
  - `enum FromProgram { Data(Value), Reply { id: u64, result: Result<Value, String> } }`; parts B and C add `Options`, `Info`, `Secret`
  - `wire::{start, settings, action}(…) -> String`: one line each, ending in `\n`; `action` carries `from: "tile"`
  - `life::Life::on(&mut self, event: Event, now: Instant) -> Vec<Effect>`
  - `Event { Wanted, Unwanted, Allowed, Forbidden, FilesChanged, Started(u64), Heard(u64), Exited(u64), FailedToStart(u64, String), Retry, Quit, Tick }`; `Effect { Start, CloseInput, Kill, Publish(State) }`
  - `enum State { Idle, Starting, Running, Waiting, Stopped { message: String } }`, in JSON `{ "state": "stopped", "message": "…" }`

- [ ] **Step 1: Write the failing tests,** messages: a line cut anywhere, `\r\n`, a UTF-8 mark at the start, invalid UTF-8, an unknown `type`; `data` over 64 KiB and `reply` over 4 MiB are `Bad`; a line that never ends is dropped past 4 MiB, its memory freed, and the next line is read; `Bad` tells the size, never the text.
- [ ] **Step 2: Write the failing tests,** life, with a clock given by the test:
  - no `Start` without both `Wanted` and `Allowed`;
  - `Unwanted`: `CloseInput` after 10 s, `Kill` 3 s later; `Wanted` within the 10 s cancels it;
  - it exits alone: started again after 5 s, 30 s, then 5 min; the fifth failure in a row gives `Stopped`, and only `Retry`, `FilesChanged` or a new agreement leaves it; 60 s of running with one good line sets the count back to zero;
  - `Forbidden` kills at once; `FilesChanged` stops, then starts only once the old one is gone; `Quit` closes the input and kills after 1 s at most.
- [ ] **Step 3: Run** `cargo test -p berth-core`. Expected: FAIL, then **implement** and PASS. **Commit** `feat: decide when a widget's program runs`.

### Task 4: Run it

**Files:**
- Create: `apps/berth/src-tauri/src/external/program/{mod.rs,copy.rs,log.rs,launch.rs}` and tests, `src/commands/program.rs`
- Modify: `external/{mod.rs,install.rs}`, `main.rs`, `build.rs`, `capabilities/{tile,settings}.json`, `grants.rs`, `crates/berth-shell/src/paths.rs`

**Interfaces:**
- Consumes: tasks 1, 2, 3.
- Produces:
  - `settings` window alone: `external_allow(widget: String, seen: Access) -> Result<(), Refusal>`, `external_forbid(widget)`, `external_restart(widget)`, `external_open_log(widget)`, `external_page(widget: Option<String>)` (whose page is open; `None` when closed or hidden)
  - `tile-*` alone: `external_data() -> Value` and `external_action(name: String, payload: Value) -> Result<Value, String>`. Rust finds the widget from the calling window's label; a view never names it. `external_restart_tile()` for the tile's button
  - event `external-data`, payload the data, sent to that widget's tiles only
  - `ExternalView.program: Option<State>`; the data is never in the snapshot
  - folders under `%LOCALAPPDATA%\Berth`: `widget-run\<id>\<token>`, `widget-data\<id>`, `widget-logs\<id>.log`

- [ ] **Step 1: Write the failing tests:**
  - copy: links and names starting with a dot are left out; more than 100 MiB is refused; the copy's `widget.json` is read again and its `Access` compared: not covered, nothing starts and the widget waits for an agreement;
  - old copies go at startup and once their program is gone; one still held is tried again later, without an error on screen;
  - launchers: PowerShell gets `-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass`, reads and writes UTF-8, and takes a path with `'` and spaces; Python tries `py`, then `python`, and exit code 9009 counts as not installed;
  - log: 256 KiB, then the older half goes; lines are dated; a `Bad` line is noted with its size;
  - actions: payload 64 KiB, 32 waiting at most, 10 s to answer; a late or unknown reply is dropped; the view's error is « Le programme n’a pas répondu. »; if the program stops, all who wait are told at once;
  - `data` faster than one a second: the last one wins;
  - `grants.rs`: each command belongs to its window alone.
- [ ] **Step 2: Implement.** One thread for the machine, one for each pipe; writing goes through a queue of 64 messages, and a program that no longer reads is stopped as a failure. Replacing and uninstalling a widget stop its program and wait until it is gone, then remove its copy; uninstalling also removes its data and log.
- [ ] **Step 3: Check** with clippy for Windows from Linux; Pim runs `cargo test --workspace` on Windows. Expected: PASS. **Commit** `feat: run the program of an allowed widget`.

### Task 5: Ask, show and send

**Files:**
- Create: `apps/berth/src/views/settings/pages/widget/{Consent.tsx,ProgramRows.tsx}`, `apps/berth/src/views/widget/ProgramCard.tsx`, and tests
- Modify: `useInstaller.tsx`, `AboutWidget.tsx`, `ExternalFrame.tsx`, `FrameHost.tsx`, `InstalledPreview.tsx`, `lib/ipc.ts`, `src-tauri/frame/{frame.js,frame.test.js}`, `views/gallery/Gallery.tsx`

**Interfaces:**
- Consumes: tasks 1 and 4.
- Produces: in the frame, `{ type: "send", n, name, payload }` to Berth and `{ type: "reply", n, result | error }` back; the view's `send(name, payload)` returns a promise. `ExternalSetting` does not change in part A.

- [ ] **Step 1: Write the failing tests:**
  - the question « Autoriser « Mon jeu » ? », with « Il lance un programme sur ce PC : mon-jeu.exe. Ce programme peut faire tout ce que vous pouvez faire, comme lire vos fichiers ou aller sur Internet. » and « Berth n’a pas vérifié ce widget. N’acceptez que si vous faites confiance à son auteur. »; buttons « Pas maintenant », which has the focus, and « Autoriser »; Escape and Enter on opening do not allow;
  - it sends the `access` it showed; refused with `BadValue`, it closes and says « Ce widget a changé. Relisez ce qu’il demande. »;
  - it opens after installing a `.zip`, from « Autoriser… », and from the gallery's « Ajouter », never by itself;
  - a tile without agreement: « Ce widget attend votre accord. » and « Autoriser… », and **no frame is loaded**, in the preview either; after five failures: the message and « Relancer »; while it starts again, the view stays with its last data;
  - the page: « Accès autorisé », « Lance mon-jeu.exe », « Retirer l’accord »; « Journal du programme », « Ouvrir »;
  - `send` counts in the limit of 20 messages a second; an answer to a frame already replaced is dropped; the preview's `send` is refused; the preview gets the data.
- [ ] **Step 2: Implement,** then run Vitest, `tsc`, eslint, prettier and compare with the mockups. Expected: PASS. **Commit** `feat: ask before a widget runs its program`.

### Task 6: Prove part A

**Files:**
- Create: `examples/widgets/disque/{widget.json,view.js,disque.ps1}` (free space of the disks, one action), `tools/win-test/trial/program.ps1`, `tools/win-test/hostile-program/`
- Modify: `external-trial.ps1`, `docs/external-widgets.md`, `docs/adr/0022-external-widgets.md`, `AGENTS.md`, the READMEs

Runs on a GitHub runner only, by Pim. A check that did not run fails the trial.

- [ ] **Step 1: Add the phase:**
  - without agreement no process starts, whatever the view sends; with it, the example shows its data and answers its action;
  - Berth killed with `taskkill /F`, then closed normally: no process of the widget, nor its grandchild, after 2 s;
  - the hostile program floods both outputs, stops reading, and starts a child that tries to leave the job: the memory of Berth grows by less than 50 MiB, the clock tile keeps time;
  - `widget.json` changed to another program while running: it stops and waits for an agreement;
  - the author's `.exe` can be overwritten in the folder while it runs, and the new one starts;
  - after uninstalling, `widget-run`, `widget-data` and `widget-logs` hold nothing of it.
- [ ] **Step 2: Write** the guide (messages, launchers, limits, the example) and the ADR, with « What this does not protect from ». **Commit** `feat: prove and describe widget programs`. Part A can be delivered.

---

## Part B: a place, lists and lines from the program

### Task 7: Read and carry them

**Files:**
- Modify: `external/{values.rs,values/parse.rs,manifest.rs,wire.rs,frames.rs}`, `core/external.rs`, `snapshot.rs`, `external/program/mod.rs`, `packages/widgets/src/{snapshot.ts,externalGuards.ts}`

**Interfaces:**
- Produces:
  - `SettingKind::Place { default: Option<PlaceDefault> }` (`"weather"` or absent), `Choice { default: Option<String>, options, options_from: Option<String> }`, `Info { from: String }`
  - stored place: `"weather"`, `{ "name", "lat", "lon" }` or nothing. `Core::given_values(&self, kind: &WidgetKind) -> Values`, what views and programs receive: the place resolved to `{ name, lat, lon }` or `null`, and `null` without agreement; `info` left out
  - `FromProgram::Options(BTreeMap<String, Vec<ChoiceOption>>)`, `FromProgram::Info(BTreeMap<String, InfoLine>)` with `InfoLine { text: String, tone: Tone }`
  - event `external-live { widget, options, info }` to the settings window only, and command `external_live(widget)` for its current value
- [ ] **Step 1: Write the failing tests:** `lat` in ±90, `lon` in ±180, `name` 1 to 100 characters; a widget with a `place` and no program asks for an agreement; the weather's city changes, and the program gets a new `settings`; before the agreement neither the view, the program nor the preview gets the place; 100 options at most, an unknown setting's list is dropped; a chosen value that is no longer listed is kept; options and lines are forgotten when the program stops; `default` is refused on `info` and on a choice with `optionsFrom`; a `when` cannot name a `place` nor an `info`.
- [ ] **Step 2: Implement, run** the checks of task 4. Expected: PASS. **Commit** `feat: give a widget a place and its program's lists`.

### Task 8: Draw them

**Files:**
- Create: `pages/widget/{PlaceRow.tsx,LiveRows.tsx}`
- Modify: `ExternalSettings.tsx`, `CitySearch.tsx`, `Consent.tsx`

- [ ] **Step 1: Write the failing tests:** « Comme la météo » and « Un autre lieu »; the search finds a city, or reads « 48.8566, 2.3522 »; it says that an address is not accepted; the agreement adds « Il connaît le lieu choisi. »; a list that is not there yet is disabled, with « En attente du programme… »; a kept value that is not listed shows as « Choix absent de la liste »; `info` shows its line with its tone, or « Rien pour le moment. »; the program's text is shown as text.
- [ ] **Step 2: Implement, run** the checks of task 5. Expected: PASS. **Commit** `feat: draw a widget's place, lists and lines`. Part B can be delivered once the example uses them.

---

## Part C: keys and accounts

### Task 9: Keep a secret

**Files:**
- Create: `crates/berth-core/src/external/secret.rs`, `apps/berth/src-tauri/src/external/secrets.rs`
- Modify: `crates/berth-shell/src/credentials.rs`, `external/{values/parse.rs,wire.rs}`, `external/program/{mod.rs,log.rs}`, `external/install.rs`, `commands/program.rs`

**Interfaces:**
- Produces:
  - `struct Secret(String)`: no `Serialize`, no `Clone`, `Debug` writes `Secret(…)`, `expose(&self) -> &str`; 1 to 2,560 bytes, the limit of Windows
  - `SettingKind::Secret { optional: bool }`, `SettingKind::Account { fields: Vec<AccountField> }`, `AccountField { Email, Username, Password, Code }`, one to four, without repeat
  - in `credentials`: `write_as(target: &str, user: &str, secret: &str)`, `read_user(target: &str) -> io::Result<Option<String>>`, `targets(prefix: &str) -> io::Result<Vec<String>>`. The account's label is the credential's user name, so an e-mail is not in `settings.json`
  - targets: `Berth/widget/<id>/<setting>`
  - `settings` window alone: `external_secret_set(widget, key, value)`, `external_secret_clear(widget, key)`, `external_sign_in(widget, key, fields: BTreeMap<AccountField, String>) -> Result<(), String>`, `external_sign_out(widget, key)`
  - in `values`, a `secret` or an `account` is `true` or `false`; the accounts' labels in `external_live`, for the settings page alone
  - `FromProgram::Secret { setting, value: Option<Secret> }`, accepted for an `account` only
- [ ] **Step 1: Write the failing tests:**
  - « secret » and « account » are refused when two ids differ only by case: Windows does not tell their targets apart;
  - no serialized settings, snapshot, event, error or log line holds the test's secret, by searching for it in each;
  - the log replaces every known secret, and every field of the sign-in under way, with `•••`, even cut between two reads;
  - `secrets` is in `start` and `settings`, and only there; a widget not allowed gets none;
  - sign-in: 60 s; the answer is `{ secret, label }`, label 1 to 100 characters; the fields are dropped as soon as they are written; the page closed, the program stopped, the agreement withdrawn or the widget uninstalled before the answer: nothing is kept; two sign-ins at once: the second is refused;
  - a program's error is shown cut at 300 characters, and never logged; without an answer: « Le programme n’a pas répondu. »;
  - the program sends `null`: the account is signed out and the page asks again;
  - uninstalling removes every target under `Berth/widget/<id>/`, even when `widget.json` is broken, and not those of `<id>-2`; if Windows refuses, the uninstall says so.
- [ ] **Step 2: Implement, run** the checks of task 4. Expected: PASS. **Commit** `feat: keep a widget's secrets in the credential manager`.

### Task 10: Type a key, sign in

**Files:**
- Create: `pages/widget/{SecretRow.tsx,AccountRow.tsx}`
- Modify: `ExternalSettings.tsx`, `Consent.tsx`, `lib/ipc.ts`

- [ ] **Step 1: Write the failing tests:** a masked field, « Enregistrer », then « Clé enregistrée » and « Retirer »; « · facultative » with `optional`; the kept value is never asked back from Rust; the field empties as soon as it is sent, whether it works or not, and when the page is left; the account's fields in the order declared, « Se connecter », then the label and « Se déconnecter »; while it waits, the button is disabled and says « Connexion… »; the program's error under the form, as text; the agreement adds « Il reçoit le mot de passe que vous tapez. »; fields have `autocomplete="off"`, and no console message holds a value; a `when` on an account shows its settings once signed in.
- [ ] **Step 2: Implement, run** the checks of task 5. Expected: PASS. **Commit** `feat: sign in to a widget's account`.

### Task 11: Prove and record part C

**Files:**
- Modify: `tools/win-test/trial/program.ps1`, `examples/widgets/disque`, `docs/external-widgets.md`, `docs/adr/0022-external-widgets.md`, `AGENTS.md`, the READMEs
- Create: `docs/recette/2026-12-31-widget-programs.md`

- [ ] **Step 1: Add to the trial:** sign in with a random password against the example's fake account, have the program print it on its error output, make it crash, then kill Berth. Search the password in UTF-8 and UTF-16 in every file under `%LOCALAPPDATA%\Berth` and `%APPDATA%\Berth`, the WebView2 folder included: no match. The control writes it in a file there first and must be found. After uninstalling, `cmdkey /list` shows no `Berth/widget/` target.
- [ ] **Step 2: The hostile view** looks for secrets in all it receives, and asks for the settings commands: nothing.
- [ ] **Step 3: Write** the guide and the French acceptance list: agreement, refusal, withdrawal, update of the widget, key, sign-in, wrong password, sign-out, launcher missing, « Relancer », log, uninstall, Berth killed, PC asleep.
- [ ] **Step 4: Run** every Linux command that CI runs; Pim runs the Windows suite and the trial. Expected: PASS. **Commit** `docs: describe widget programs and secrets`. The coordinator has the whole branch reviewed and asks the owner before any push.

## Choices for the owner

**Settled on 2026-12-31: the agreement is asked again at each new version** of a widget that runs a program, and when a .zip replaces it. Until the person agrees, the program does not run and is given nothing, but its keys, accounts and settings stay: only withdrawing the agreement erases them. A program changed in its folder under the same version is not noticed.

The plan follows the recommendation; another answer changes only the task named. The first differs from the approved spec, which only asks again when `widget.json` declares something new: until the owner agrees, task 4 keeps the spec's rule. If they do, installing over a widget calls `forbid_external` first, and task 5's question follows.

1. **A new `.zip` replaces a widget that was allowed, with the same program name.** *Recommended:* ask again. The code is new and may come from someone else, though its declaration did not change. A file the author saves in the folder still asks nothing. Other way: keep the agreement, as the spec says.
2. **« Retirer l’accord » and the saved keys and accounts.** *Recommended:* erase them too, since trust is withdrawn; the person types them again if they change their mind. Other way: keep them, unused, until the widget is uninstalled (task 9).
3. **Three deliveries, A then B then C, or one.** *Recommended:* three. Each is useful alone and part C, the most delicate, gets its own trial. Other way: one larger delivery.
