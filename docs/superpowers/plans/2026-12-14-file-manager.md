# File Manager Choice Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A permanent, hideable « Fichiers » slot in the dock whose program, and the search's « ouvrir le dossier », come from a « Gestionnaire de fichiers » setting (Explorateur, Total Commander, Personnalisé).

**Architecture:** `berth-core` gains a pure `files` module (the manager setting and the command line for each action) and a `DockEntry::Files` slot resolved from that setting. `berth-shell` only runs an executable with parameters and finds Total Commander in the registry. The app routes the dock's launch of the slot and the search's reveal through one `files::open` that falls back to Explorer; the Dock settings page edits the setting.

**Tech Stack:** Rust (berth-core, berth-shell with `windows` crate, Tauri 2 app), React + TypeScript (vitest).

**Spec:** `docs/superpowers/specs/2026-12-14-file-manager-design.md` (French). Read it before any task.

## Global Constraints

- Code, identifiers and doc comments in English; every string a user sees in French, copied verbatim from this plan.
- `berth-core`: no `unsafe`, no `windows` crate, no Tauri, no file I/O (`crates/berth-core/AGENTS.md`).
- `berth-shell`: every module behind `#[cfg(windows)]`; its tests run only on Windows: `tools/win/berth-win cargo test -p berth-shell`.
- A new snapshot field is camelCase and mirrored in `packages/widgets/src/snapshot.ts` and its guard in `packages/widgets/src/snapshotGuards.ts`; the fixture `crates/berth-core/tests/fixtures/snapshot.json` is rewritten only with `BERTH_BLESS=1 cargo test -p berth-core --test snapshot_fixture`, and its diff reviewed.
- Settings schema goes from 8 to 9 (`SETTINGS_VERSION` in `crates/berth-core/src/lib.rs`).
- The path token is `{chemin}`. Explorer's executable is `C:\Windows\explorer.exe`.
- Total Commander arguments: `/O /T /L="<path>"` for both opening a folder and showing a file.
- Path rules (all managers): a path containing `"` is refused; trailing `\` are trimmed; a path empty after trimming is refused.
- Commits: conventional (`feat:`, `test:`, `docs:`), commitlint enforced. Full gate before the last commit: `tools/check.sh`.

## Review Focus

1. A program path typed or pasted with surrounding quotes or spaces (`"C:\Program Files\totalcmd\TOTALCMD64.EXE" `) → stored cleaned, works. Test in Task 4 (`set_file_manager_cleans_the_program_path`).
2. A custom « Ouvrir un dossier » template without `{chemin}`, or empty → the quoted path is appended, so a folder still opens. Test in Task 1 (`custom_template_without_token_appends_the_path`).
3. Showing a file at a drive root or a folder path ending in `\` (`C:\`, `D:\Photos\`) → trimmed, never an escaped closing quote. Test in Task 1 (`trailing_backslash_is_trimmed`).
4. A hand-edited settings file with two `files` entries, or `files` plus a pin of the manager's executable → one slot, no duplicate icon. Test in Task 2 (`normalize_keeps_one_files_slot_and_drops_its_duplicate_pin`).
5. Hiding the slot while Total Commander is also pinned as an ordinary app, then choosing it as manager and showing the slot → exactly one icon, the slot. Test in Task 4 (`showing_the_slot_absorbs_the_managers_pin`).

---

### Task 1: The file manager and its command lines (berth-core)

**Files:**
- Create: `crates/berth-core/src/files.rs`
- Modify: `crates/berth-core/src/lib.rs` (add `pub mod files;`)

**Interfaces:**
- Produces:
  ```rust
  pub const EXPLORER_EXE: &str = r"C:\Windows\explorer.exe";
  pub const PATH_TOKEN: &str = "{chemin}";

  #[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
  #[serde(tag = "kind", rename_all = "camelCase")]
  pub enum FileManager {
      #[default] Explorer,
      #[serde(rename_all = "camelCase")] TotalCommander { exe: String },
      #[serde(rename_all = "camelCase")] Custom { name: String, exe: String, open_args: String, reveal_args: String },
  }
  pub enum FileAction<'a> { Launch, OpenFolder(&'a str), Reveal(&'a str) }
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub struct Command { pub exe: String, pub parameters: Option<String> }
  #[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
  pub enum CommandError { #[error("a path holding a double quote")] QuotedPath, #[error("an empty path")] EmptyPath }

  impl FileManager {
      pub fn exe(&self) -> &str;            // EXPLORER_EXE for Explorer
      pub fn is_explorer(&self) -> bool;
      pub fn name(&self) -> String;
      pub fn key(&self) -> AppKey;          // AppKey::exe(self.exe())
      pub fn command(&self, action: FileAction<'_>) -> Result<Command, CommandError>;
  }
  ```
  JSON shapes are exactly the spec's: `{"kind":"explorer"}`, `{"kind":"totalCommander","exe":…}`, `{"kind":"custom","name":…,"exe":…,"openArgs":…,"revealArgs":…}`.

- [ ] **Step 1: Write the failing tests** in `files.rs` `#[cfg(test)] mod tests`:

```rust
#[test] fn explorer_commands() {
    let m = FileManager::Explorer;
    assert_eq!(m.command(FileAction::Launch).unwrap(), Command { exe: EXPLORER_EXE.into(), parameters: None });
    assert_eq!(m.command(FileAction::OpenFolder(r"C:\a b")).unwrap().parameters.as_deref(), Some(r#""C:\a b""#));
    assert_eq!(m.command(FileAction::Reveal(r"C:\a b\f,1.txt")).unwrap().parameters.as_deref(), Some(r#"/select,"C:\a b\f,1.txt""#));
}
#[test] fn total_commander_commands() {
    let m = FileManager::TotalCommander { exe: r"C:\tc\TOTALCMD64.EXE".into() };
    assert_eq!(m.command(FileAction::Launch).unwrap(), Command { exe: r"C:\tc\TOTALCMD64.EXE".into(), parameters: None });
    assert_eq!(m.command(FileAction::OpenFolder(r"C:\d")).unwrap().parameters.as_deref(), Some(r#"/O /T /L="C:\d""#));
    assert_eq!(m.command(FileAction::Reveal(r"C:\d\f.txt")).unwrap().parameters.as_deref(), Some(r#"/O /T /L="C:\d\f.txt""#));
}
#[test] fn custom_replaces_every_token() // open_args `"{chemin}" /x "{chemin}"` → both replaced
#[test] fn custom_empty_reveal_opens_the_files_folder() // reveal_args "" , Reveal(r"C:\d\f.txt") → open_args applied to r"C:\d"
#[test] fn custom_template_without_token_appends_the_path() // open_args "/n" → `/n "C:\d"`; open_args "" → `"C:\d"`
#[test] fn trailing_backslash_is_trimmed() // Explorer OpenFolder(r"D:\Photos\") → `"D:\Photos"`; Reveal(r"C:\") → `/select,"C:"`
#[test] fn quoted_or_empty_paths_are_refused() // `C:\a"b` → QuotedPath; `\\` and "" → EmptyPath; for all three kinds
#[test] fn names() // Explorer "Explorateur de fichiers"; TC "Total Commander"; Custom name "  " + exe r"C:\x\dopus.exe" → "dopus"; Custom name "Opus" → "Opus"
#[test] fn key_is_the_programs_exe_key() // Explorer key == AppKey::exe(EXPLORER_EXE).0 == "exe:c:\\windows\\explorer.exe"
#[test] fn json_shapes() // round-trip the three spec JSON shapes above
```

- [ ] **Step 2: Run** `cargo test -p berth-core files::` — Expected: FAIL (module missing).
- [ ] **Step 3: Implement** `files.rs` per the Interfaces. Path rules first (Global Constraints), then the template. The parent folder of a path is the text before its last `\` (the core is OS-agnostic: no `std::path`); a path without `\` is its own folder. A custom name falls back to the exe's file name after the last `\`, without a case-insensitive `.exe`.
- [ ] **Step 4: Run** `cargo test -p berth-core files::` — Expected: PASS. Then `cargo clippy -p berth-core --all-targets -- -D warnings`.
- [ ] **Step 5: Commit** `feat: add the file manager's command lines to the core`

### Task 2: The Files slot in the dock model (berth-core)

**Files:**
- Modify: `crates/berth-core/src/dock/mod.rs` (variant, `FilesSlot`, `default_dock`), `crates/berth-core/src/dock/entries.rs` (`normalize`), `crates/berth-core/src/dock/view.rs` (`dock_view`, `DockItemView::App.files`), `crates/berth-core/src/files.rs` (`slot`)
- Test: the same files' test modules

**Interfaces:**
- Consumes: `FileManager::{key, name, exe}` (Task 1).
- Produces:
  ```rust
  // dock/mod.rs
  pub enum DockEntry { App { … }, Separator, Files }      // Files serializes as {"kind":"files"}
  pub struct FilesSlot { pub key: AppKey, pub name: String, pub target: String }
  pub fn default_dock() -> Vec<DockEntry>                  // vec![DockEntry::Files]
  // dock/entries.rs
  pub fn normalize(entries: Vec<DockEntry>, files_key: &AppKey) -> Vec<DockEntry>
  // dock/view.rs
  pub fn dock_view(entries: &[DockEntry], files: &FilesSlot, running: &[RunningApp],
                   active: Option<&AppKey>, icons: &dyn Fn(&AppKey) -> Option<String>) -> Vec<DockItemView>
  // DockItemView::App gains `files: bool` (JSON `files`), true only for the slot.
  // files.rs
  impl FileManager { pub fn slot(&self) -> FilesSlot }    // key(), name(), exe() as target
  ```

- [ ] **Step 1: Write the failing tests**
  - `entries.rs`: `normalize_keeps_one_files_slot_and_drops_its_duplicate_pin`: `[app("x"), Files, sep, Files, app(files_key)]` with `files_key = "x"` → `[Files]` (the `x` pin is dropped wherever it stands, the second `Files` and the separator left dangling go). `separator_may_follow_the_files_slot`: `[Files, SEP, app("a")]` unchanged. `without_the_slot_the_managers_pin_stays`: `[app("x")]`, key `x` → unchanged. Existing tests pass `&AppKey("none".into())`.
  - `view.rs`: `files_slot_shows_as_a_pinned_app`: entries `[Files, app("a")]`, slot `{key "x", name "Total Commander", target "C:\\x.exe"}`, running `x` with 1 window → first item `App { key "x", name "Total Commander", pinned: true, running: true, files: true, … }`, `x` not repeated after the automatic separator; ordinary apps have `files: false`.
  - `mod.rs`: `files_entry_json_is_kind_files`: `serde_json::to_string(&DockEntry::Files)` == `{"kind":"files"}`; `default_dock() == vec![DockEntry::Files]`.
- [ ] **Step 2: Run** `cargo test -p berth-core dock::` — Expected: FAIL to compile.
- [ ] **Step 3: Implement.** In `normalize`, `Files` counts as an app for the separator rules; scan first for whether a `Files` exists, and only then drop `App` entries whose key is `files_key`. Update the callers (`Core::new`, `Core::normalize_dock`, `Core::dock_items`) to pass `&self.settings.file_manager.key()` / `.slot()`: until Task 3 adds that field, pass `&FileManager::Explorer` to keep the crate compiling, with a `// Task 3` note removed there. Fix `apps/berth/src-tauri/src/dock/running/pinned.rs` match with a `DockEntry::Files => None` arm for now (Task 6 replaces it).
- [ ] **Step 4: Run** `cargo test -p berth-core` — Expected: PASS except `tests/snapshot_fixture.rs` (the new `files` field). Rebless it: `BERTH_BLESS=1 cargo test -p berth-core --test snapshot_fixture`, check the diff only adds `"files": false` to app items, run again → PASS.
- [ ] **Step 5: Commit** `feat: add the Files slot to the dock model`

### Task 3: Settings version 9 and the migration (berth-core)

**Files:**
- Modify: `crates/berth-core/src/settings/schema.rs` (`file_manager` field + default), `crates/berth-core/src/settings/migrate.rs`, `crates/berth-core/src/lib.rs` (`SETTINGS_VERSION = 9` and its test), `crates/berth-core/src/core/mod.rs` and `core/dock.rs` (replace Task 2's `FileManager::Explorer` placeholders with `self.settings.file_manager`)

**Interfaces:**
- Produces: `Settings.file_manager: FileManager` (JSON `fileManager`, default `{"kind":"explorer"}`).

- [ ] **Step 1: Write the failing tests** in `migrate.rs`:
  - `v8_explorer_pin_becomes_the_files_slot_in_place`: dock `[app notepad, {"kind":"app","key":"exe:c:\\windows\\explorer.exe","name":"Explorateur de fichiers","target":"C:\\Windows\\explorer.exe"}, separator, app paint]` at version 8 → `[App notepad, Files, Separator, App paint]`, `file_manager == FileManager::Explorer`, `version == 9`.
  - `v8_without_explorer_pin_gets_no_slot`: dock `[app notepad]` → `[App notepad]`.
  - `v9_document_is_left_as_is`: version 9 with `[App explorer pin]` and `fileManager` TC → unchanged (no conversion at 9).
  - Replace every literal `8` asserted as the resulting version in this file and `lib.rs` with `SETTINGS_VERSION`, and `assert_eq!(SETTINGS_VERSION, 9)`.
- [ ] **Step 2: Run** `cargo test -p berth-core settings::` — Expected: FAIL.
- [ ] **Step 3: Implement.** In `migrate`, after deserializing, when `from < 9`, replace each `App` whose key equals `AppKey::exe(EXPLORER_EXE)` by `DockEntry::Files` (normalization in `Core::new` drops any second one). Add the doc line `- 8 → 9: the file manager (`fileManager`, Explorer), and the Explorer pin turned into the Files slot.`
- [ ] **Step 4: Run** `cargo test -p berth-core` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: migrate the Explorer pin to the Files slot (settings v9)`

### Task 4: Core intents and the snapshot (berth-core)

**Files:**
- Modify: `crates/berth-core/src/core/dock.rs`, `crates/berth-core/src/core/mod.rs` (`Refusal`, snapshot), `crates/berth-core/src/snapshot.rs` (`SettingsView`)
- Test: `crates/berth-core/src/core/dock_tests.rs`

**Interfaces:**
- Consumes: Tasks 1–3.
- Produces:
  ```rust
  // Refusal gains: EmptyProgram ("emptyProgram", #[error("no program")]), FilesSlot ("filesSlot", #[error("the Files slot cannot be unpinned")])
  impl Core {
      pub fn file_manager(&self) -> &FileManager;
      pub fn set_file_manager(&mut self, manager: FileManager) -> Result<(), Refusal>;
      pub fn set_files_in_dock(&mut self, on: bool);
      pub fn pinned_targets(&self) -> Vec<(AppKey, String)>;   // every pinned app, the slot as (slot.key, slot.target)
      pub fn is_files_key(&self, key: &AppKey) -> bool;        // slot shown and key == manager key
  }
  // SettingsView gains file_manager: FileManager (JSON fileManager), files_in_dock: bool (JSON filesInDock)
  ```

- [ ] **Step 1: Write the failing tests** in `dock_tests.rs`:
  - `set_file_manager_cleans_the_program_path`: TC exe `  "C:\tc\TOTALCMD64.EXE" ` → stored `C:\tc\TOTALCMD64.EXE`; same for custom `exe`.
  - `set_file_manager_refuses_an_empty_program`: TC exe `" "` and custom exe `""` → `Err(Refusal::EmptyProgram)`, setting unchanged.
  - `the_files_slot_cannot_be_unpinned`: `dock_pin(&explorer_key, false)` → `Err(Refusal::FilesSlot)`, dock unchanged.
  - `files_slot_target_follows_the_manager`: after setting TC, `dock_target(&tc_key) == Some(tc_exe)`, `is_files_key(&tc_key)`, the snapshot's first dock item has key `tc_key`, name `Total Commander`, `files: true`; the slot keeps its index.
  - `hiding_the_slot_removes_it_with_its_separator` / `showing_the_slot_puts_it_first`: `set_files_in_dock(false)` on `[Files, Sep, a]` → `[a]`, `files_in_dock == false`; `set_files_in_dock(true)` → `[Files, a]`; calling it twice changes nothing.
  - `showing_the_slot_absorbs_the_managers_pin`: slot hidden, TC pinned as `App`, manager set to TC, `set_files_in_dock(true)` → `[Files, …]` without the TC `App`.
  - `dock_move_counts_the_files_slot`: `[Files, a, b]`, `dock_move(&b, 0)` → `[b, Files, a]`.
  - `pinned_targets_include_the_slot`.
- [ ] **Step 2: Run** `cargo test -p berth-core core::` — Expected: FAIL.
- [ ] **Step 3: Implement.** Program path cleaning is `trim()` then `trim_matches('"')` then `trim()`. `pinned_at` and `dock_move`'s rank filter treat `Files` as the entry whose key is the manager's key. `dock_pin(key, true)` on the shown slot's key changes nothing. `set_files_in_dock(false)` uses `take_pinned`. Both setters end with `normalize_dock()`. `files_in_dock` in the snapshot is `dock.contains(&DockEntry::Files)`.
- [ ] **Step 4: Run** `cargo test -p berth-core` → rebless the fixture (`BERTH_BLESS=1 …`), check the diff adds `fileManager: {"kind":"explorer"}` and `filesInDock` only, run again → PASS. `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo doc -p berth-core --no-deps`.
- [ ] **Step 5: Commit** `feat: let the core set the file manager and show or hide the Files slot`

### Task 5: Running a command and finding Total Commander (berth-shell)

**Files:**
- Modify: `crates/berth-shell/src/launch.rs` (replace `Launch::Reveal` by `Launch::Command`)
- Create: `crates/berth-shell/src/total_commander.rs`
- Modify: `crates/berth-shell/src/lib.rs` (`mod total_commander;`, `pub use total_commander::total_commander_exe;`)

**Interfaces:**
- Produces:
  ```rust
  pub enum Launch { App(String), Uri(String), File(String), Command { exe: String, parameters: Option<String> } }
  pub fn total_commander_exe() -> Option<String>;
  ```
  `Launch::Reveal` is removed; its quoting rules now live in `berth_core::files`.

- [ ] **Step 1: Write the failing tests**
  - `launch.rs`: `a_command_runs_its_exe_with_its_parameters`: `shell_target(&Launch::Command { exe: r"C:\tc\TOTALCMD64.EXE".into(), parameters: Some(r#"/O /T /L="C:\d""#.into()) })` → `(r"C:\tc\TOTALCMD64.EXE", Some(r#"/O /T /L="C:\d""#))`; empty `exe` → `InvalidInput`. Delete the `Reveal` tests.
  - `total_commander.rs`: pure `fn exe_in(dir: &str, exists: &dyn Fn(&str) -> bool) -> Option<String>`; `prefers_the_64_bit_exe` (`dir\TOTALCMD64.EXE` then `dir\TOTALCMD.EXE`), `trailing_backslash_in_install_dir` (`C:\tc\` → `C:\tc\TOTALCMD64.EXE`), `none_when_neither_exists`.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-shell` — Expected: FAIL.
- [ ] **Step 3: Implement.** `total_commander_exe`: `RegGetValueW` with `RRF_RT_REG_SZ` (expands `REG_EXPAND_SZ`) on value `InstallDir` of `Software\Ghisler\Total Commander`, under `HKEY_CURRENT_USER` then `HKEY_LOCAL_MACHINE` (pattern: `crates/berth-shell/src/status/theme.rs`), each through `exe_in`; then `%ProgramFiles%\totalcmd` through `exe_in`. Every `unsafe` block carries its `// SAFETY:` comment and source link, as in the crate.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth-shell` and `tools/win/berth-win cargo clippy -p berth-shell --all-targets -- -D warnings` — Expected: PASS (the app will not compile until Task 6; run these two only).
- [ ] **Step 5: Commit** `feat: run a command line and find Total Commander in the shell`

### Task 6: Opening through the manager, with the Explorer fallback (app)

**Files:**
- Create: `apps/berth/src-tauri/src/files.rs`, `apps/berth/src-tauri/src/commands/files.rs`
- Modify: `apps/berth/src-tauri/src/main.rs` (modules, `invoke_handler`), `apps/berth/src-tauri/src/commands/mod.rs`, `apps/berth/src-tauri/src/search.rs` (`Target::Reveal`), `apps/berth/src-tauri/src/dock/running/actions.rs` (`click`), `apps/berth/src-tauri/src/dock/running/pinned.rs` (`read_pinned`)

**Interfaces:**
- Consumes: `Core::{file_manager, set_file_manager, set_files_in_dock, pinned_targets, is_files_key}` (Task 4), `FileManager::command`, `FileAction` (Task 1), `Launch::Command`, `total_commander_exe` (Task 5).
- Produces:
  ```rust
  // files.rs
  pub fn open(app: &AppHandle, action: FileAction<'_>) -> io::Result<()>;
  fn plan(manager: &FileManager, action: FileAction<'_>) -> Result<(Command, Option<Command>), CommandError>; // (manager's, Explorer's fallback; None for Explorer)
  // commands/files.rs — Tauri commands
  set_file_manager(app, manager: FileManager) -> Result<(), Refusal>
  set_files_in_dock(app, on: bool) -> Result<(), Refusal>
  file_program_exists(path: String) -> bool
  detect_total_commander() -> Option<String>
  ```

- [ ] **Step 1: Write the failing tests** in `files.rs`: `explorer_has_no_fallback` (`plan(&Explorer, Reveal(p))` → `.1 == None`); `another_manager_falls_back_to_explorer_for_the_same_action` (`plan(&TC, Reveal(r"C:\d\f.txt"))` → `.1 == Some(Explorer's Reveal command)`); `a_refused_path_has_no_plan` (`QuotedPath`).
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth` — Expected: FAIL.
- [ ] **Step 3: Implement.**
  - `open`: clone the manager under the core lock, release it, `plan`, run the first with `berth_shell::launch(&Launch::Command{…})`; on error with a fallback, `log::line(&format!("files: {exe} failed ({e}), Explorer instead"))` and run the fallback; a `CommandError` maps to `io::ErrorKind::InvalidInput`.
  - `search.rs`: `Target::Reveal(path) => files::open(app, FileAction::Reveal(&path))`.
  - `actions.rs` `click`: on `Click::Launch`, when `core.is_files_key(key)`, call `files::open(app, FileAction::Launch)` instead of `Launch::File(target)`.
  - `pinned.rs`: take `core.pinned_targets()` instead of matching `DockEntry`.
  - `commands/files.rs`: the two setters go through `app::intent` (as `set_dock_magnify`), then `running::refresh_pinned(&app)` so the slot's icon is read for the new key. `file_program_exists`: `Path::new(path.trim().trim_matches('"').trim()).is_file()`. `detect_total_commander`: `berth_shell::total_commander_exe()`.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth` and `tools/win/berth-win cargo clippy -p berth --all-targets -- -D warnings` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: open folders and files with the chosen file manager`

### Task 7: Snapshot types, intents and the dock menu (views)

**Files:**
- Modify: `packages/widgets/src/snapshot.ts`, `packages/widgets/src/snapshotGuards.ts`, `apps/berth/src/lib/ipc.ts`, `apps/berth/src/views/menu/DockMenu.tsx`
- Test: `apps/berth/src/lib/snapshot.test.ts`, `apps/berth/src/views/menu/DockMenu.test.tsx`

**Interfaces:**
- Consumes: the snapshot JSON of Task 4, the commands of Task 6.
- Produces:
  ```ts
  export type FileManager =
    | { kind: "explorer" }
    | { kind: "totalCommander"; exe: string }
    | { kind: "custom"; name: string; exe: string; openArgs: string; revealArgs: string };
  // SettingsView: fileManager: FileManager; filesInDock: boolean
  // DockItemView app: files: boolean
  // ipc.ts Refusal adds "emptyProgram" | "filesSlot"; intents:
  setFileManager: (manager: FileManager) => invoke<void>("set_file_manager", { manager }),
  setFilesInDock: (on: boolean) => invoke<void>("set_files_in_dock", { on }),
  fileProgramExists: (path: string) => invoke<boolean>("file_program_exists", { path }),
  detectTotalCommander: () => invoke<string | null>("detect_total_commander"),
  ```

- [ ] **Step 1: Write the failing tests**: `snapshot.test.ts` — the fixture passes the guard and has `fileManager: { kind: "explorer" }`, `filesInDock` boolean; a settings object with `fileManager: { kind: "custom", exe: "x" }` (fields missing) fails the guard; an app item without `files` fails. `DockMenu.test.tsx` — `the Files slot has no pin entry`: an app with `files: true, pinned: true` shows « Nouvelle fenêtre » and no « Désépingler du dock »; an ordinary pinned app still shows it.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test` — Expected: FAIL.
- [ ] **Step 3: Implement** the types, guards, intents, and hide the pin button when `app.files`.
- [ ] **Step 4: Run** `pnpm --filter @berth/app test`, `pnpm --filter @berth/widgets test`, `pnpm -r exec tsc --noEmit` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: show the Files slot in the dock views`

### Task 8: The « Gestionnaire de fichiers » group of the Dock page (views)

**Files:**
- Create: `apps/berth/src/views/settings/pages/FileManagerGroup.tsx`
- Modify: `apps/berth/src/views/settings/pages/Dock.tsx` (render the group under « Loupe au survol »; subtitle `Taille, espacement, loupe et gestionnaire de fichiers.`)
- Test: `apps/berth/src/views/settings/pages/Dock.test.tsx`

**Interfaces:**
- Consumes: `SettingsView.fileManager`, `filesInDock`, the four intents (Task 7).
- Produces: `export function FileManagerGroup({ settings }: { settings: SettingsView })`.

Copy (verbatim): select label `Gestionnaire de fichiers`, options `Explorateur de fichiers` / `Total Commander` / `Personnalisé`; switch `Afficher dans le dock`; fields `Programme`, `Nom`, `Ouvrir un dossier`, `Montrer un fichier`; help `{chemin} est remplacé par le dossier ou le fichier.`; warning `Programme introuvable`. Inputs follow `Aircraft.tsx` (native `<input>`/`<select>` with the page's classes).

- [ ] **Step 1: Write the failing tests** in `Dock.test.tsx`:
  - `choosing Total Commander fills the detected program`: `detect_total_commander` resolves `C:\tc\TOTALCMD64.EXE` → `set_file_manager` called with `{ kind: "totalCommander", exe: "C:\\tc\\TOTALCMD64.EXE" }`.
  - `Total Commander not found leaves the program empty and Explorer stored`: detect resolves `null` → no `set_file_manager` call, the `Programme` field is empty and shown.
  - `a custom manager is sent once its program is filled`: typing then blurring `Programme` sends `{ kind: "custom", name: "", exe, openArgs: "\"{chemin}\"", revealArgs: "" }` (`openArgs` pre-filled with `"{chemin}"`).
  - `a missing program is flagged`: stored TC exe, `file_program_exists` resolves `false` → « Programme introuvable » visible.
  - `the switch shows or hides the slot`: toggling `Afficher dans le dock` calls `set_files_in_dock` with the opposite of `filesInDock`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test Dock` — Expected: FAIL.
- [ ] **Step 3: Implement.** Text fields keep a local draft and send on blur or Enter (the snapshot overwrites the draft only when the stored value changes). The selected option is local state initialised from `fileManager.kind`, so « Total Commander » can stay selected with an empty program while Explorer is still stored. `file_program_exists` runs on mount and after each send, for `totalCommander` and `custom`.
- [ ] **Step 4: Run** `pnpm --filter @berth/app test`, `pnpm exec eslint .`, `pnpm -r exec tsc --noEmit` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: choose the file manager in the Dock settings`

### Task 9: Full gate, bench and spec status

**Files:**
- Create: `docs/recette/file-manager.md`
- Modify: `docs/superpowers/specs/2026-12-14-file-manager-design.md` (status line), `crates/berth-core/AGENTS.md` (add `files` to « What lives here »; schema version 9)

- [ ] **Step 1: Run** `tools/check.sh`, then `tools/win/berth-win cargo test --workspace` — Expected: PASS.
- [ ] **Step 2: Bench on the owner's Windows** (`tools/win/berth-win run`), with an existing v8 settings file, and record each row (expected / observed) in `docs/recette/file-manager.md`:
  1. after the upgrade, the Explorer pin is the slot at the same place; no « Désépingler du dock » in its menu;
  2. choose Total Commander: the field is pre-filled, the slot's icon and name become Total Commander's;
  3. click the slot with TC closed (it starts), with TC open (it comes forward), then in front (it minimizes);
  4. search a file, « ouvrir le dossier »: TC opens a tab there — note whether the cursor is on the file (spec: « À vérifier au banc »);
  5. rename the TC exe: the slot's click and the search open Explorer; the Dock page shows « Programme introuvable »;
  6. « Afficher dans le dock » off then on: the slot leaves, then comes back first;
  7. back to Explorateur: everything as before the feature.
- [ ] **Step 3: Update** the spec's status line (implemented, bench date, result of row 4) and `crates/berth-core/AGENTS.md`.
- [ ] **Step 4: Commit** `docs: record the file manager bench`
