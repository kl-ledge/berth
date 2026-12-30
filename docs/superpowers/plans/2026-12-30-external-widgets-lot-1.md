# External Widgets, Lot 1 (Views and Settings) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Anybody can drop a folder with `widget.json` and `view.js`, or install a `.zip`, and place, resize and set that widget like one of Berth's own.

**Architecture:** `berth-core` parses manifests, checks values and publishes the installed widgets in the snapshot. The app scans the folder every 2 s, serves its files through a custom protocol and installs archives. The tile hosts the view in the sandboxed frame proven by lot 0; the views turn a published widget into a `WidgetManifest`, so the menu, the gallery and the settings treat it like the others.

**Tech Stack:** Rust, Tauri 2.13.1, WebView2, React, Vitest, the `zip` crate (already in `Cargo.lock`).

**Spec:** `docs/superpowers/specs/2026-12-30-external-widgets-design.md`. Mockup, the reference for layout and copy: `docs/mockups/berth-external-widgets.html`. Trial: `docs/recette/2026-12-30-external-widget-frame.md`. Starting code: branch `spike/external-widget-frame` (copy ideas, never merge it).

## Global Constraints

- Lot 1 has no program, no web call, no secret and no consent. A manifest with `program`, `web` or a `secret` setting is an error: « « program » demande une version plus récente de Berth. » (same for the others).
- `berth-core`: no Windows, no Tauri, no disk. `unsafe` and Win32 only in `berth-shell`. A command validates, calls, returns.
- Id: `^[a-z][a-z0-9-]{1,31}$`, equal to the folder's name, never one of Berth's own kinds. League of Legends stays built in.
- Frame: `sandbox="allow-scripts"` alone; address `http://berth-widget.<id>-widget.localhost`; the CSP of `spike_frame.rs` on **every** answer, errors included; WebRTC removed in all frames.
- Limits: archive 100 MiB unpacked and 2 000 entries, file served 10 MiB, `widget.json` 64 KiB, text value 500 characters.
- French on screen, English in code. Copy comes from the mockup, word for word.
- Commits: Conventional Commits, no scope. No release in this plan.

## Review Focus

- `widget.json` saved half-way or invalid while its tiles are placed: tiles, position and settings stay, the list shows the error, and all comes back once the file is right (tasks 2, 3).
- `widget.json` written by Notepad with a UTF-8 BOM: accepted (task 1).
- A `.zip` made on a Mac (`__MACOSX/`, `.DS_Store`) or by GitHub (one top folder): installs (task 6).
- A file of the widget open elsewhere during a replacement or an uninstall: refused with a message, nothing half deleted (task 6).
- A setting removed or retyped by an update: the old value is ignored and the default used, never an error (task 1).

---

### Task 1: Read a manifest and its values

**Files:**
- Create: `crates/berth-core/src/external/{mod,manifest,values}.rs`, with their tests
- Modify: `crates/berth-core/src/lib.rs`

**Interfaces:**
- Produces:
  - `parse_manifest(folder: &str, bytes: &[u8]) -> Result<Manifest, ManifestError>`; `ManifestError`'s `Display` is the French line shown.
  - `Manifest { id: WidgetKind, name, description: String, version, author, icon: Option<String>, sizes: Vec<Size>, settings: Vec<SettingSpec> }`
  - `SettingSpec { id, label: String, menu: bool, kind: SettingKind }`; `SettingKind::{Text{default}, Number{default,min,max}, Date{default}, Toggle{default}, Choice{default,options}}`, serialized as `{ id, label, type, default, … }`
  - `BUILT_IN_KINDS: &[&str]`; `effective(specs: &[SettingSpec], stored: &Values) -> Values`; `accept(spec: &SettingSpec, value: &Value) -> bool`; `type Values = BTreeMap<String, serde_json::Value>`

- [ ] **Step 1: Write the failing tests**, one per line, asserting the exact text where one is given:
  - the countdown's `widget.json` (spec example with `titre`, `date`) parses; the same bytes after `EF BB BF` too;
  - no `sizes`: `widget.json : « sizes » est absent.`; an empty, repeated or unknown size: `widget.json : « sizes » n'est pas valide.`
  - `id` other than the folder: `widget.json : « id » doit être le nom du dossier.`; `id` in `BUILT_IN_KINDS`: `« clock » est un widget de Berth.`
  - `format: 2`: `Ce widget demande une version plus récente de Berth.`; `program`, `web`, `secret`: the line in Global Constraints;
  - not JSON, or over 64 KiB: `widget.json n'est pas lisible.`
  - `menu: true` on a `text`, two settings with one id, a default outside its choices: `« settings » n'est pas valide`;
  - unknown fields are ignored; `icon` must match `^M[MmLlHhVvCcSsQqTtAaZz0-9 .,-]+$`, else it is dropped;
  - `effective` gives defaults, keeps stored values of the right type, ignores unknown keys and wrong types; `accept` refuses 501 characters, a number outside `min..=max`, `2027-02-30`, and a value outside the choices.
- [ ] **Step 2: Run** `cargo test -p berth-core external`. Expected: FAIL to compile, module missing.
- [ ] **Step 3: Implement** the interfaces above. Read into `serde_json::Value` first, so that each error names its field.
- [ ] **Step 4: Run** the same command, then `cargo clippy -p berth-core --all-targets -- -D warnings`. Expected: PASS.
- [ ] **Step 5: Add the test** in `apps/berth/src-tauri/src/sources/mod.rs` that `BUILT_IN_KINDS` equals `manifest_kinds()` (it runs in CI Windows). **Commit** `feat: read the manifest of an external widget`.

### Task 2: Installed widgets in the state

**Files:**
- Create: `crates/berth-core/src/core/external.rs` and its tests
- Modify: `crates/berth-core/src/settings/{schema,migrate}.rs`, `lib.rs` (`SETTINGS_VERSION` 22), `snapshot.rs`, `core/mod.rs`, the snapshot fixture, `packages/widgets/src/{snapshot,snapshotGuards}.ts` and their tests, `AGENTS.md` (schema number)

**Interfaces:**
- Consumes: Task 1.
- Produces:
  - `Settings::external: BTreeMap<String, Values>`, stored values by widget id.
  - `Found { folder: String, manifest: Result<Manifest, String>, revision: u64 }`; `Core::set_external(Vec<Found>) -> bool` (changed); `Core::set_external_value(&WidgetKind, &str, Value) -> Result<(), Refusal>` with the new `Refusal::BadValue`; `Core::forget_external(&WidgetKind)`; `Core::smallest_size(&WidgetKind) -> Size`.
  - `Snapshot::external: Vec<ExternalView>`: `{ id, name, description, version, author, icon, sizes, settings, values, error, revision }`, sorted by name without case, those in error last. TS mirror `ExternalWidget`.

- [ ] **Step 1: Write the failing tests:**
  - a v21 file reads as v22 with no external values, and nothing else changes;
  - a widget whose manifest turns into an error keeps its tiles and its stored values; `values` come back when it parses again;
  - `set_external_value` refuses an unknown widget, an unknown key and a refused value, and stores a good one;
  - `forget_external` drops the values and leaves the instances;
  - `smallest_size` is `Small` for a built-in kind and `Large` for `sizes: ["large"]`;
  - the TS guard rejects an `external` entry without `id`, and accepts the regenerated fixture.
- [ ] **Step 2: Run** `cargo test -p berth-core` and `pnpm --filter @berth/widgets test`. Expected: FAIL.
- [ ] **Step 3: Implement.** Regenerate the fixture the way `tests/snapshot_fixture.rs` says.
- [ ] **Step 4: Run** both again, with `pnpm -r exec tsc --noEmit`. Expected: PASS.
- [ ] **Step 5: Commit** `feat: keep installed widgets and their settings`.

### Task 3: Find the folders and serve their files

**Files:**
- Create: `apps/berth/src-tauri/src/external/{mod,scan,serve}.rs`, `apps/berth/src-tauri/frame/{frame.html,frame.js}`
- Modify: `main.rs`, `app.rs`, `windows.rs`, `tauri.conf.json` (`frame-src: http:` in both policies), `crates/berth-shell/src/paths.rs` (`widgets_dir()`, `%APPDATA%\Berth\widgets`)

**Interfaces:**
- Consumes: `Found`, `Core::set_external`.
- Produces: `external::start(&AppHandle)`; `external::rescan(&AppHandle)`; `serve::respond(root: &Path, host: &str, path: &str) -> Response<Vec<u8>>`; `serve::NO_WEBRTC`.
- Frame messages: parent to frame `render { size, now, settings, data: null, tokens, bare }`, `ping`; frame to parent `ready`, `pong`, `press { button }`, `menu`, `hover { over }`, `failed`.

- [ ] **Step 1: Write the failing tests** (temp folders):
  - `scan(root)` finds a good folder, reports a bad manifest, and skips files, names that start with `.` and folders without `widget.json`; the revision changes when `view.js` changes, not when nothing does;
  - `respond` serves `view.js` and `img/a.png` with their types; `/__berth/frame.html` and `/__berth/frame.js` come from Berth even when the folder holds the same names;
  - 404 for `../`, `..%2f`, a backslash, a drive, an alternate stream (`view.js:x`), a link that leaves the folder, an unknown id, a host that is not `<id>-widget.localhost`, and a file over 10 MiB;
  - every answer, 404 included, carries the policy, `Access-Control-Allow-Origin: *`, `X-Content-Type-Options: nosniff` and `Cache-Control: no-store`.
- [ ] **Step 2: Implement.** One thread scans every 2 s by names, sizes and dates, and calls `rescan` only on a change. `respond` compares canonical paths. `frame.js` reports `failed` when the import or `render` throws, and hands `render` a `send` that rejects (« Ce widget n'a pas de programme. »). The page carries the Geist font, the `--at-*` tokens and the `berth-*` classes of `bare.css`.
- [ ] **Step 3: Run** the pure tests and clippy through `cargo xwin` as in `apps/berth/AGENTS.md`'s rules and the lot 0 plan. Expected: PASS, no warning.
- [ ] **Step 4: Commit** `feat: find external widgets and serve their files`.

### Task 4: The view in its tile

**Files:**
- Create: `apps/berth/src/views/widget/{ExternalFrame,ExternalMessage}.tsx` and tests, `apps/berth/src/lib/manifests.ts` and test, `apps/berth/src-tauri/src/commands/external.rs`, `crates/berth-shell/src/{pointer,webview_process}.rs`
- Modify: `WidgetWindow.tsx`, `ContextMenu.tsx`, `menu/{sizes,ownEntries}.ts`, `packages/widgets/src/menu.ts`, `ipc.ts`, `main.rs`, `build.rs`, `capabilities/{tile,tile-menu}.json`

**Interfaces:**
- Consumes: `ExternalWidget`, the frame messages.
- Produces:
  - `manifestIn(snapshot, kind): WidgetManifest | undefined` and `manifestsOf(snapshot): WidgetManifest[]` (Berth's, then the external ones without error). `ContextMenu`, `sizes.ts` and `WidgetWindow` use them in place of `manifestFor`.
  - Menu intent `setExternal { widget, key, value }`; command `external_set(widget, key, value)`.
  - Commands for tiles: `external_press(id, button)`, `external_menu(id)`, `external_hover(id, over)`, `external_stop(id)`.
  - `berth_shell::pointer_over(WindowHandle) -> bool`, `button_down(Button) -> bool`, `stop_frame_process(&ICoreWebView2, origin: &str) -> io::Result<u32>`.

- [ ] **Step 1: Write the failing tests:**
  - the eight of the spike's `ExternalFrame.test.tsx`, with the per-widget address and the narrowed `frame-src`;
  - more than 20 gesture messages in a second: the rest is dropped;
  - `failed`, and five missed pings, show « Ce widget a rencontré une erreur. » with « Recharger », which mounts a new frame; missed pings call `external_stop` first, and the new frame waits for its answer;
  - a new `revision` reloads the frame; a new value only sends `render`;
  - an uninstalled widget shows the mockup's « Widget indisponible » tile; one with a manifest error shows the error card with the widget's folder name;
  - `manifestIn` finds a built-in and an external kind; a `menu: true` choice appears in the menu, checked on its value;
  - Rust: `external_press` drags only with the left button down and the pointer over that tile; `external_menu` opens only within 2 s of a right press accepted the same way; both refuse otherwise (decision extracted as `gesture::allowed(down, over, armed_since) -> bool`).
- [ ] **Step 2: Run** `pnpm --filter @berth/app test`. Expected: FAIL.
- [ ] **Step 3: Implement.** `pointer_over` uses the window under the cursor, not the rectangle, so that a tile under another window refuses. `stop_frame_process` asks `GetProcessExtendedInfos` and ends only a renderer whose frames all belong to `origin`.
- [ ] **Step 4: Run** the app tests, tsc, ESLint and the xwin clippy. Expected: PASS.
- [ ] **Step 5: Commit** `feat: show an external widget in its tile`.

### Task 5: The settings page

**Files:**
- Create: `apps/berth/src/views/settings/pages/{InstalledWidgets,ExternalSettings}.tsx`, `apps/berth/src/views/settings/controls/Dialog.tsx`, `pages/external.css`, and tests
- Modify: `pages/Widgets.tsx`, `jump.ts`, `SettingsWindow.tsx`, `ipc.ts`, `commands/mod.rs`, `windows/settings.rs`, `capabilities/settings.json`

**Interfaces:**
- Consumes: `snapshot.external`, `external_set`.
- Produces: `Dialog({ title, children, actions, onClose })`; a settings jump with an optional `target`: `{ external: id }` or `"install"`; `open_settings(page, highlight, target)`.

- [ ] **Step 1: Write the failing tests:**
  - the list shows « 1.0.0 · Camille », only the parts that exist, an error in place of them, and « Réglages » only for a widget with settings;
  - with no widget, the group says « Aucun widget installé. » and keeps its two buttons;
  - each setting type draws its control and sends `external_set`; text waits 400 ms after the last key;
  - a jump to `{ external: "compte-a-rebours" }` scrolls to its section and lights it;
  - `Dialog` takes the focus on its first button, keeps Tab inside, closes on Escape and gives the focus back.
- [ ] **Step 2: Run** the app tests. Expected: FAIL. **Step 3: Implement** after the mockup, external sections straight after the group. **Step 4: Run** again, with tsc and ESLint. Expected: PASS.
- [ ] **Step 5: Compare** `node tools/render/settings.cjs <out> dark` and `light`, with new shots for the list and a section, against the mockup side by side. Fix the differences.
- [ ] **Step 6: Commit** `feat: list external widgets and their settings`.

### Task 6: Install, replace, uninstall, add

**Files:**
- Create: `apps/berth/src-tauri/src/external/install.rs` and tests, `crates/berth-shell/src/file_dialog.rs`
- Modify: `Cargo.toml` (`zip`, deflate only), `commands/external.rs`, `capabilities/{settings,gallery}.json`, `InstalledWidgets.tsx`, `views/gallery/Gallery.tsx`, `gallery.rs`

**Interfaces:**
- Consumes: `parse_manifest`, `rescan`, `forget_external`, `smallest_size`, `Dialog`, the jump's `target`.
- Produces: `external_pick() -> Picked` (`cancelled` | `invalid { file, reason }` | `ready { token, name, version, replaces }`), `external_install(token) -> Result<(), String>`, `external_uninstall(id) -> Result<(), String>`, `external_open_folder()`.

- [ ] **Step 1: Write the failing tests** on built archives:
  - `widget.json` at the root, in one top folder, and beside `__MACOSX/` and `.DS_Store`: installed under its `id`;
  - no `widget.json`: « « photos.zip » ne contient pas de widget.json. »; a bad manifest gives its own line;
  - an entry with `..`, an absolute path, a drive or a link, over 100 MiB unpacked (counted while reading), over 2 000 entries: refused, and nothing is left on disk;
  - a replacement keeps the values and swaps folders by renaming; when the second rename fails, the old folder is back;
  - an uninstall renames first, then deletes; a locked file refuses with « Un fichier de ce widget est utilisé par un autre programme. » and the widget still works; a folder that is a link loses the link, not its target;
  - the gallery lists external widgets with « Par Camille », hides those in error, ends with « Un autre widget », and places the smallest declared size.
- [ ] **Step 2: Implement.** Unpack into `widgets\.staging-<token>`, on the same volume and ignored by the scan; clear old ones at start. A token is used once.
- [ ] **Step 3: Run** every check of tasks 4 and 5. Expected: PASS. Render the dialogs and the gallery against the mockup.
- [ ] **Step 4: Commit** `feat: install and remove external widgets`.

### Task 7: Attack it on Windows, and document it

**Files:**
- Create: `tools/win-test/external-trial.ps1`, `tools/win-test/hostile/{widget.json,view.js}`, `examples/widgets/compte-a-rebours/`, `docs/external-widgets.md`
- Modify: `.github/workflows/ci-windows.yml`, `docs/widgets.md`, `docs/adr/{0010,0022}*.md`, the base spec's « Hors périmètre », `README.md`, the `AGENTS.md` files

- [ ] **Step 1: Turn the spike's script and hostile view into a check that fails by itself.** It installs both widgets by copying folders, and exits 1 on any `BREACH`, a missing control, a wrong cell after a drag, or a view still using the processor 5 s after « Bloquer ». Add what the review of lot 0 asked for: forged `press`, `menu` and `hover`; one policy violation recorded per attempt; addresses that answer; a control outside the frame for each network attempt. The probe reports through its screen and a debug-only command, absent from release builds.
- [ ] **Step 2: Add the job `external-frame`** to `ci-windows.yml`, beside the others: `tauri build --debug --no-bundle`, then the script; captures kept 14 days. Expected: green, and red when `sandbox` or the policy is removed (try both once, on a throwaway commit).
- [ ] **Step 3: Write `docs/external-widgets.md`** in French, one page that suffices alone: the two files, every field, every setting type, `render`, the tokens, the three sizes, what a view cannot do, how to try and pack it, and a full example. **Test it:** give only that page to a fresh agent with « fais-moi un widget qui affiche un dé à lancer », and run the result in the frame. Fix the page until it works at the first try.
- [ ] **Step 4: Update the other documents,** and run every check once more: `cargo test -p berth-core`, `pnpm -r test`, tsc, ESLint, Prettier, TypeDoc, the xwin clippy.
- [ ] **Step 5: Commit** `docs: explain how to make an external widget`, push, and open the pull request. In it, list what only the owner's release can show: real glass, 125 and 150 % screens, several screens.
