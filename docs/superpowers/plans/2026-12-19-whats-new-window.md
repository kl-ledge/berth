# « Quoi de neuf » window Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** At the first start after an update that brings features, open a « Quoi de neuf » window that plays the release video and lists the new features; reopen it from Réglages › À propos.

**Architecture:** `berth-core::whats_new` is a pure decision: installed version, last seen version and the releases that ship notes → what to show. The settings file gains `lastSeenVersion` (schema 18). The app crate's `build.rs` lists `apps/berth/public/whats-new/*.json|*.webm` into a generated constant, hands it to the core at start, and opens a reused, frameless `whats-new` window after the bar and the dock, deferred while a fullscreen window covers the primary monitor. The view reads the notes JSON from `dist/` and plays the embedded WebM.

**Tech Stack:** Rust (berth-core, Tauri 2 app crate), React 19 + TypeScript, Vitest, Playwright render tools.

**Spec:** `docs/superpowers/specs/2026-12-18-whats-new-design.md` (mockup `docs/mockups/whats-new-window/README.md`, canvas https://claude.ai/artifact/66Mrd7fZ8sBBKySxoov8xQ).

Work on a branch (`feat/whats-new-window`), never on `main`.

## Global Constraints

- `SETTINGS_VERSION` goes from 17 to **18**; the new field is `last_seen_version: Option<String>` (`lastSeenVersion` on disk). A file of schema ≤ 17 reads it as `None`.
- Version grammar: `MAJOR.MINOR.PATCH` with an optional `-suffix`; a pre-release sorts below its final version (`0.18.0-rc.1 < 0.18.0`). Anything else is unreadable. No new dependency (no `semver` crate in `berth-core`).
- Window label `whats-new`; view `index.html?view=whats-new&…`; logical size 640 wide, height `min(700, work height − 48)`; frameless, transparent, no shadow, not resizable, centred, focused; close only hides.
- French copy, exactly: « Quoi de neuf dans Berth {installed} », « Fermer », « Lire la vidéo », « Mettre la vidéo en pause », « Lire », « Berth {version} » (group heading, only with several versions), « À revoir dans Réglages › À propos. », « Continuer », « Quoi de neuf » (About row label), « {first title}, arrivé avec la {version}. » (About row description), « Voir ».
- Video: `muted`, `playsInline`, `loop`; autoplay only when `motionLevel() === "full"`; otherwise `currentTime = poster` and a centred « Lire » button. The card keeps the theme; the video area background is `#221f1b` in both themes.
- A new command: function in `src-tauri/src/commands/…`, `generate_handler!` in `main.rs`, the allow-list in `build.rs`, a capability, a method on `intents` in `src/lib/ipc.ts` (`commands/allow_list.rs` fails otherwise).
- Code, identifiers and doc comments in English; shown text in French. `//!` on every module, `///` on public items, TSDoc on exports.
- `cargo test -p berth` does not run on Linux: run `berth-core` tests, Vitest, tsc, ESLint, Prettier, TypeDoc here; the app crate is checked by `ci-windows.yml` and on the owner's machine (`tools/win/berth-win cargo test -p berth`).

## Review Focus

1. **Settings from 0.17.x (no `lastSeenVersion`) updated to a fix-only release whose previous final has notes**: shows that previous final's notes once, then never again (Task 1 test `missing_last_seen_shows_newest_notes_at_or_below_installed`).
2. **A fullscreen game is running when Berth starts after an update**: no window until it leaves the primary monitor, then it opens once; quitting Berth in between shows it at the next start (Task 3 tests `due_waits_while_primary_is_fullscreen`, `nothing_is_written_while_waiting`).
3. **The newest video is in the package but its version is outside the interval** (user already saw it): the window lists the older versions' notes without a video (Task 1 test `video_only_when_its_version_is_in_the_interval`).
4. **A downgrade, or the same version restarted**: no window, and `lastSeenVersion` never goes down (Task 1 tests `rollback_shows_nothing`, `seen_never_goes_down`).
5. **A notes file that fails to load or parse in the view** (hand-edited, missing): the window still shows its title and « Continuer », lists the versions that did load, and closing still marks them seen (Task 5 test `a_missing_notes_file_is_skipped`).

---

### Task 1: The decision in `berth-core::whats_new`

**Files:**
- Create: `crates/berth-core/src/whats_new.rs`
- Modify: `crates/berth-core/src/lib.rs` (`pub mod whats_new;`)

**Interfaces:**
- Produces:
  - `pub struct Version { major: u64, minor: u64, patch: u64, pre: Option<String> }` with `Version::parse(&str) -> Option<Version>`, `Ord` (final above its pre-releases; pre-releases compare by their suffix string), `Display` giving the original form.
  - `pub struct Release { pub version: String, pub video: bool }` — one notes file, `video` when its `.webm` is embedded.
  - `#[derive(Debug, Clone, PartialEq, Eq, Serialize)] #[serde(rename_all = "camelCase")] pub struct WhatsNewView { pub installed: String, pub versions: Vec<String>, pub video: Option<String> }` — `versions` newest first; `video` is the version whose `.webm` plays.
  - `pub fn at_start(installed: &str, last_seen: Option<&str>, releases: &[Release]) -> Option<WhatsNewView>`
  - `pub fn on_demand(installed: &str, releases: &[Release]) -> Option<WhatsNewView>`
  - `pub fn seen(last_seen: Option<&str>, installed: &str) -> String` — the higher of the two readable versions; `installed` when `last_seen` is `None` or unreadable.

- [ ] **Step 1: Write the failing tests** in `#[cfg(test)] mod tests` (helper `r(v, video)` builds a `Release`):

```rust
#[test] fn versions_order_with_prereleases_below_finals() {
    assert!(Version::parse("0.18.0-rc.1").unwrap() < Version::parse("0.18.0").unwrap());
    assert!(Version::parse("0.9.9").unwrap() < Version::parse("0.10.0").unwrap());
    assert_eq!(Version::parse("0.18"), None);
    assert_eq!(Version::parse("v0.18.0"), None);
}
#[test] fn first_start_after_a_feature_release_shows_its_notes_and_video() {
    let v = at_start("0.18.0", Some("0.17.3"), &[r("0.17.0", false), r("0.18.0", true)]).unwrap();
    assert_eq!((v.installed.as_str(), v.versions.clone(), v.video.as_deref()), ("0.18.0", vec!["0.18.0".to_string()], Some("0.18.0")));
}
#[test] fn every_version_of_the_interval_is_listed_newest_first() {
    let v = at_start("0.19.1", Some("0.17.3"), &[r("0.17.0", false), r("0.18.0", false), r("0.19.0", true)]).unwrap();
    assert_eq!(v.versions, ["0.19.0", "0.18.0"]);
}
#[test] fn video_only_when_its_version_is_in_the_interval() {
    let v = at_start("0.19.1", Some("0.18.5"), &[r("0.18.0", false), r("0.19.0", false), r("0.17.0", true)]).unwrap();
    assert_eq!((v.versions.clone(), v.video), (vec!["0.19.0".to_string()], None));
}
#[test] fn nothing_when_the_interval_has_no_notes() { assert_eq!(at_start("0.17.3", Some("0.17.2"), &[r("0.17.0", true)]), None); }
#[test] fn rollback_shows_nothing() { assert_eq!(at_start("0.17.0", Some("0.18.0"), &[r("0.17.0", true)]), None); }
#[test] fn same_version_shows_nothing() { assert_eq!(at_start("0.18.0", Some("0.18.0"), &[r("0.18.0", true)]), None); }
#[test] fn missing_last_seen_shows_newest_notes_at_or_below_installed() {
    let v = at_start("0.18.1", None, &[r("0.17.0", false), r("0.18.0", true), r("0.19.0", false)]).unwrap();
    assert_eq!((v.versions.clone(), v.video.as_deref()), (vec!["0.18.0".to_string()], Some("0.18.0")));
}
#[test] fn unreadable_last_seen_counts_as_missing() { assert_eq!(at_start("0.18.0", Some("bogus"), &[r("0.18.0", true)]).unwrap().versions, ["0.18.0"]); }
#[test] fn unreadable_installed_shows_nothing() { assert_eq!(at_start("dev", Some("0.17.0"), &[r("0.18.0", true)]), None); }
#[test] fn on_demand_prefers_installed_then_newest_below() {
    assert_eq!(on_demand("0.18.0", &[r("0.17.0", false), r("0.18.0", true)]).unwrap().versions, ["0.18.0"]);
    assert_eq!(on_demand("0.18.2", &[r("0.17.0", false), r("0.18.0", true), r("0.19.0", false)]).unwrap().versions, ["0.18.0"]);
    assert_eq!(on_demand("0.16.0", &[r("0.17.0", true)]), None);
}
#[test] fn seen_never_goes_down() {
    assert_eq!(seen(Some("0.18.0"), "0.17.0"), "0.18.0");
    assert_eq!(seen(Some("0.17.0"), "0.18.0"), "0.18.0");
    assert_eq!(seen(None, "0.18.0"), "0.18.0");
    assert_eq!(seen(Some("bogus"), "0.18.0"), "0.18.0");
}
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p berth-core whats_new`
Expected: FAIL, `whats_new` not found.

- [ ] **Step 3: Implement the module.** Releases with an unreadable version are ignored. `at_start`: `last_seen` readable → the releases in `(last_seen, installed]`; otherwise → the single newest release `≤ installed`. `video` = the newest release of `versions` whose `video` is true. `on_demand` = the newest release `≤ installed`, alone. Return `None` when `versions` is empty.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p berth-core whats_new && cargo clippy -p berth-core --all-targets -- -D warnings`
Expected: PASS, no warnings.

- [ ] **Step 5: Commit**

```bash
git add crates/berth-core/src/whats_new.rs crates/berth-core/src/lib.rs
git commit -m "feat: decide when the what's new window opens"
```

### Task 2: `lastSeenVersion` in the settings (schema 18)

**Files:**
- Modify: `crates/berth-core/src/lib.rs` (`SETTINGS_VERSION = 18`, test renamed `settings_version_is_eighteen`)
- Modify: `crates/berth-core/src/settings/schema.rs` (field, `Default` gives `None`)
- Modify: `crates/berth-core/src/settings/migrate.rs` (doc line `- 17 → 18: the last « Quoi de neuf » seen (\`lastSeenVersion\`, absent: before the window existed);` and tests)
- Modify: `apps/berth/src-tauri/src/startup.rs` (`decide` gains `version: &str`; `FirstRun` and `Recovered` set `last_seen_version = Some(version)`), its call in `app.rs`
- Modify: `crates/berth-core/tests/fixtures/snapshot.json` if the settings appear in it (`BERTH_BLESS=1`, reviewed)

**Interfaces:**
- Produces: `Settings::last_seen_version: Option<String>`; `startup::decide(loaded, path, primary, version: &str)`.

- [ ] **Step 1: Write the failing tests**

```rust
// migrate.rs
#[test] fn a_v17_file_has_no_last_seen_version() {
    let s = migrate(serde_json::json!({"version":17}), 17).unwrap();
    assert_eq!((s.version, s.last_seen_version), (18, None));
}
#[test] fn last_seen_version_round_trips() {
    let s = migrate(serde_json::json!({"version":18,"lastSeenVersion":"0.18.0"}), 18).unwrap();
    assert_eq!(s.last_seen_version.as_deref(), Some("0.18.0"));
}
// startup.rs (Windows tests)
#[test] fn a_first_run_has_seen_the_installed_version() {
    let (start, _) = decide(Ok(LoadOutcome::FirstRun), &path(), &primary(), "0.18.0");
    assert!(matches!(start, Start::Run { settings, .. } if settings.last_seen_version.as_deref() == Some("0.18.0")));
}
#[test] fn a_recovered_file_has_seen_the_installed_version() { /* same with Recovered */ }
#[test] fn a_loaded_file_keeps_its_last_seen_version() { /* Loaded with None stays None */ }
```

- [ ] **Step 2: Run** `cargo test -p berth-core settings` — Expected: FAIL (no field, version 17).
- [ ] **Step 3: Implement**: the field after `bar_widgets`, doc `/// The newest version whose « Quoi de neuf » was shown or skipped; `None` for a file written before schema 18.`; bump the constant; pass `env!("CARGO_PKG_VERSION")` to `decide` from `app::setup`; update the existing `decide` test calls.
- [ ] **Step 4: Run** `cargo test -p berth-core` (all 348+ pass; bless the snapshot fixture only if it now differs, and read the diff). Expected: PASS.
- [ ] **Step 5: Commit** `feat: remember the last what's new seen` (schema 18).

### Task 3: The core holds the pending window

**Files:**
- Create: `crates/berth-core/src/core/whats_new.rs` (an `impl Core` block, tests in `crates/berth-core/src/core/whats_new_tests.rs`, following `bar.rs` / `bar_tests.rs`)
- Modify: `crates/berth-core/src/core/mod.rs` (fields `releases: Vec<Release>`, `whats_new_pending: Option<WhatsNewView>`; snapshot field)
- Modify: `crates/berth-core/src/snapshot.rs` (`pub whats_new: Option<String>`: the version « Voir » opens, from `on_demand`)
- Modify: `apps/berth/src/lib/snapshot.ts` (`whatsNew: string | null`), `crates/berth-core/tests/fixtures/snapshot.json` (`BERTH_BLESS=1`, reviewed)

**Interfaces:**
- Consumes: Task 1 (`Release`, `WhatsNewView`, `at_start`, `on_demand`, `seen`), Task 2 (`last_seen_version`).
- Produces:
  - `Core::set_releases(&mut self, releases: Vec<Release>) -> bool` — stores them, computes `at_start`; with nothing to show, writes `seen` into the settings and returns `true` when they changed (the caller saves); with something, keeps it pending and returns `false`.
  - `Core::whats_new_due(&self) -> Option<WhatsNewView>` — the pending view when no fullscreen window covers the primary monitor (`self.fullscreen.is_fullscreen(&self.primary().id)`), else `None`.
  - `Core::whats_new_on_demand(&self) -> Option<WhatsNewView>`.
  - `Core::whats_new_closed(&mut self) -> bool` — clears the pending view, writes `seen(last_seen, installed)`, returns whether the settings changed.

- [ ] **Step 1: Write the failing tests** with four helpers defined at the top of `whats_new_tests.rs`: `core_with_last_seen(last_seen, installed)` = `Core::new(Settings { last_seen_version, ..Settings::default() }, one_primary_monitor(), installed)` (reuse the monitor helper of `core/tests.rs`), `r(version, video)` = `Release`, `primary_id()`, and `covering(monitor, window)` / `uncovering(window)` = an `Observation` with `covers` set or `None`:

```rust
#[test] fn nothing_to_show_marks_the_version_seen_at_once() {
    let mut core = core_with_last_seen(Some("0.18.0"), "0.18.1");
    assert!(core.set_releases(vec![r("0.18.0", true)]));
    assert_eq!(core.settings().last_seen_version.as_deref(), Some("0.18.1"));
    assert_eq!(core.whats_new_due(), None);
}
#[test] fn a_pending_window_is_due_and_writes_nothing_yet() {
    let mut core = core_with_last_seen(Some("0.17.3"), "0.18.0");
    assert!(!core.set_releases(vec![r("0.18.0", true)]));
    assert_eq!(core.whats_new_due().unwrap().versions, ["0.18.0"]);
    assert_eq!(core.settings().last_seen_version.as_deref(), Some("0.17.3"));
}
#[test] fn due_waits_while_primary_is_fullscreen() {
    let mut core = core_with_last_seen(Some("0.17.3"), "0.18.0");
    core.set_releases(vec![r("0.18.0", true)]);
    core.observe_window(covering(primary_id(), 7));
    assert_eq!(core.whats_new_due(), None);
    core.observe_window(uncovering(7));
    assert!(core.whats_new_due().is_some());
}
#[test] fn nothing_is_written_while_waiting() { /* fullscreen, no close → last_seen unchanged */ }
#[test] fn closing_marks_seen_and_clears_pending() {
    let mut core = core_with_last_seen(Some("0.17.3"), "0.18.0");
    core.set_releases(vec![r("0.18.0", true)]);
    assert!(core.whats_new_closed());
    assert_eq!((core.whats_new_due(), core.settings().last_seen_version.as_deref()), (None, Some("0.18.0")));
}
#[test] fn the_snapshot_names_the_version_voir_opens() {
    let mut core = core_with_last_seen(Some("0.18.0"), "0.18.2");
    core.set_releases(vec![r("0.18.0", true)]);
    assert_eq!(core.snapshot().whats_new.as_deref(), Some("0.18.0"));
}
```

- [ ] **Step 2: Run** `cargo test -p berth-core whats_new` — Expected: FAIL.
- [ ] **Step 3: Implement** the methods and the snapshot field (`#[serde(rename_all = "camelCase")]` already on `Snapshot`: `whatsNew`). Bless the fixture with `BERTH_BLESS=1 cargo test -p berth-core --test snapshot_fixture` and check the diff is the one new key.
- [ ] **Step 4: Run** `cargo test -p berth-core && pnpm --filter @berth/app test -- snapshot` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: hold the what's new window until the primary screen is free`.

### Task 4: The app opens, defers and closes the window

**Files:**
- Modify: `apps/berth/src-tauri/build.rs` (scan `../public/whats-new`, write `$OUT_DIR/whats_new.rs`; `cargo:rerun-if-changed=../public/whats-new`; add `"open_whats_new"`, `"close_whats_new"` to the allow-list)
- Create: `apps/berth/src-tauri/src/windows/whats_new.rs` (create/show/hide, `whats_new_query`, `whats_new_size`)
- Create: `apps/berth/src-tauri/src/whats_new.rs` (`RELEASES` from the generated file, `start`, `try_open`, `close`)
- Create: `apps/berth/src-tauri/capabilities/whats-new.json` (`windows: ["whats-new"]`, permissions `allow-close-whats-new`, `core:window:allow-start-dragging`)
- Modify: `apps/berth/src-tauri/capabilities/settings.json` (`allow-open-whats-new`, and its description)
- Modify: `apps/berth/src-tauri/src/commands/mod.rs` (`open_whats_new`, `close_whats_new`), `main.rs` (`mod whats_new;`, handlers), `windows.rs` (`mod whats_new;` re-exports), `app.rs` (`whats_new::start` after `windows::sync` at the end of `setup`), `app/events.rs` (`whats_new::try_open_later(app)` after `observe` changes the core)

**Interfaces:**
- Consumes: Task 3 (`set_releases`, `whats_new_due`, `whats_new_on_demand`, `whats_new_closed`).
- Produces:
  - generated `pub(crate) const RELEASES: &[(&str, bool)]` — `(version, video_embedded)`, one per `*.json`, sorted by file name; `video_embedded` when `<version>.webm` exists beside it.
  - `fn whats_new_query(view: &WhatsNewView) -> String` → `installed=0.18.0&versions=0.18.0,0.17.0&video=0.18.0` (no `video=` when `None`).
  - `fn whats_new_size(work_width: f64, work_height: f64) -> (f64, f64)` → `(640.0, 700f64.min(work_height - 48.0))`.
  - Tauri commands `open_whats_new()` (settings window; opens `whats_new_on_demand`, changes nothing) and `close_whats_new()` (hides the window; `app::intent(|core| Ok(core.whats_new_closed()))`, saving when it returns `true`).

- [ ] **Step 1: Write the failing tests** (in `windows/whats_new.rs`, Windows test run):

```rust
#[test] fn the_query_lists_versions_and_the_video() {
    let v = WhatsNewView { installed: "0.19.1".into(), versions: vec!["0.19.0".into(), "0.18.0".into()], video: Some("0.19.0".into()) };
    assert_eq!(whats_new_query(&v), "installed=0.19.1&versions=0.19.0,0.18.0&video=0.19.0");
}
#[test] fn the_query_has_no_video_without_one() { /* video: None → no "&video=" */ }
#[test] fn the_window_is_640_by_700_on_a_large_screen() { assert_eq!(whats_new_size(1920.0, 1032.0), (640.0, 700.0)); }
#[test] fn the_window_shrinks_to_a_short_work_area() { assert_eq!(whats_new_size(1093.0, 590.0), (640.0, 542.0)); }
```

and in `commands/allow_list.rs` nothing new: its existing test fails until the command is in `main.rs`, `build.rs` and a capability.

- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth whats_new` — Expected: FAIL.
- [ ] **Step 3: Implement.** The window follows `windows/settings.rs`: `WebviewWindowBuilder::new(app, "whats-new", WebviewUrl::App(format!("index.html?view=whats-new&{}{}", whats_new_query(&view), surface::theme_query(None))))`, title « Quoi de neuf dans Berth », `.decorations(false).transparent(true).shadow(false).resizable(false).maximizable(false).center().focused(true)`, `popup::follow` for the glass, `CloseRequested` → `prevent_close`, hide, then the same as `close_whats_new`. An open window gets the new view by `navigate` to the new URL. `whats_new::start(app)` builds `Vec<Release>` from `RELEASES`, calls `set_releases` (saving on `true`), then `try_open`. `try_open` opens when `whats_new_due()` is `Some` and the window is not already shown; it is posted with `windows::later`, never run under the core lock. Log one line `whats new: open {versions}` / `whats new: waiting for fullscreen`.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth` and `tools/win/berth-win cargo clippy -p berth --all-targets -- -D warnings` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: open the what's new window after an update`.

### Task 5: The window's view

**Files:**
- Create: `apps/berth/src/views/whatsNew/notes.ts` (+ `notes.test.ts`): `parseWhatsNewParams`, `parseNotes`, `loadNotes`
- Create: `apps/berth/src/views/whatsNew/WhatsNewWindow.tsx` (+ `WhatsNewWindow.test.tsx`, `// @vitest-environment jsdom`), `whatsNew.css`
- Modify: `apps/berth/src/App.tsx` (route `view === "whats-new"`), `apps/berth/src/lib/ipc.ts` (`closeWhatsNew`, `openWhatsNew`)

**Interfaces:**
- Consumes: the URL of Task 4; `useSnapshot`, `useRootTheme`, `useRootAccent`, `useRootSurface`, `useRootMotion`, `motionLevel` from `src/lib/`.
- Produces:
  - `type Notes = { version: string; video?: string; poster: number; features: { title: string; text: string }[] }`
  - `parseWhatsNewParams(params: URLSearchParams): { installed: string; versions: string[]; video: string | null } | null`
  - `parseNotes(json: unknown): Notes | null` — `null` on any missing or empty field; `poster` defaults to 0.
  - `loadNotes(version: string): Promise<Notes | null>` — `fetch("/whats-new/" + version + ".json")`, `null` on failure.
    Note (final review): the notes are bundled at build time (`import.meta.glob(…, { query: "?raw", eager: true })`, looked up by `findNotes`) instead, because the CSP's `connect-src` forbids `fetch`.
  - `intents.closeWhatsNew: () => Promise<void>`, `intents.openWhatsNew: () => Promise<void>`.

- [ ] **Step 1: Write the failing tests**

```ts
it("reads versions newest first and the video", () => {
  expect(parseWhatsNewParams(new URLSearchParams("installed=0.19.1&versions=0.19.0,0.18.0&video=0.19.0"))).toEqual({ installed: "0.19.1", versions: ["0.19.0", "0.18.0"], video: "0.19.0" });
});
it("rejects notes without features", () => expect(parseNotes({ version: "0.18.0", features: [] })).toBeNull());
it("defaults the poster to 0", () => expect(parseNotes({ version: "0.18.0", features: [{ title: "T", text: "X" }] })?.poster).toBe(0));
// WhatsNewWindow.test.tsx, loadNotes mocked
it("titles the window with the installed version", …expect(screen.getByRole("heading", { name: "Quoi de neuf dans Berth 0.17.3" })));
it("shows no version heading with one version, one per version with several", …"Berth 0.18.0", "Berth 0.17.0");
it("autoplays and loops under full motion", …video.autoplay === true && video.loop && video.muted);
it("shows the poster and « Lire » under reduced motion", …video.currentTime === 1.6 && screen.getByRole("button", { name: "Lire" }));
it("has no video without one", …container.querySelector("video") === null);
it("closes on Escape, ×, and Continuer", …intents.closeWhatsNew called 3 times);
it("a_missing_notes_file_is_skipped", …loadNotes resolves null for 0.17.0 → only 0.18.0's features, « Continuer » present);
```

- [ ] **Step 2: Run** `pnpm --filter @berth/app test -- whatsNew` — Expected: FAIL.
- [ ] **Step 3: Implement** the view as the mockup draws it (Global Constraints for copy, sizes in `docs/mockups/whats-new-window/README.md`): header with `data-tauri-drag-region`, `Logo`, `<h1>`, the × (`aria-label="Fermer"`); `<video src={"/whats-new/" + notes.video} muted playsInline loop>`, `onLoadedMetadata` seeks to `poster` when not autoplaying; the controls row (button with `aria-label` switching between « Lire la vidéo » and « Mettre la vidéo en pause », a `role="progressbar"` from `timeupdate`, the `m:ss / m:ss` text); the list (`<section>` per version, `<h2>` « Berth x.y.z » only when `versions.length > 1`); the footer. Escape is a `keydown` listener on the window's document (this window only). Focus goes to the card on mount. The video uses the notes of `video`'s version.
- [ ] **Step 4: Run** `pnpm --filter @berth/app test && pnpm -r exec tsc --noEmit && pnpm exec eslint apps/berth && pnpm format:check` — Expected: PASS.
- [ ] **Step 5: Render check**: `pnpm --filter @berth/app build`, then render `index.html?view=whats-new&installed=0.17.3&versions=0.17.0&video=0.17.0` in dark and light with `node tools/render/shot.cjs` (or a copy of `settings.cjs` pointed at the view) and compare with the canvas.
- [ ] **Step 6: Commit** `feat: draw the what's new window`.

### Task 6: « Quoi de neuf » row in À propos

**Files:**
- Modify: `apps/berth/src/views/settings/pages/About.tsx`, `About.test.tsx`, `apps/berth/src/views/settings/PageView.tsx` (pass `whatsNew={snapshot.whatsNew}`)

**Interfaces:**
- Consumes: `snapshot.whatsNew` (Task 3), `loadNotes` (Task 5), `intents.openWhatsNew` (Task 4/5).

- [ ] **Step 1: Write the failing tests** in `About.test.tsx`: with `whatsNew: "0.17.0"` and `loadNotes` resolving the 0.17.0 notes, the row shows « Quoi de neuf », « Le widget Mercedes, arrivé avec la 0.17.0. » and a « Voir » button that calls `intents.openWhatsNew` once; with `whatsNew: null`, no « Quoi de neuf » text.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test -- About` — Expected: FAIL.
- [ ] **Step 3: Implement** a second `berth-row berth-seg-row` in the « Mises à jour » `Group`, button `berth-small` « Voir » through `send("open_whats_new", intents.openWhatsNew())`. While the notes load, the description is empty.
- [ ] **Step 4: Run** `pnpm --filter @berth/app test` — Expected: PASS.
- [ ] **Step 5: Commit** `feat: reopen what's new from the About page`.

### Task 7: Notes check, the 0.17.0 poster, and the docs

**Files:**
- Create: `apps/berth/src/views/whatsNew/publicNotes.test.ts` (reads every `apps/berth/public/whats-new/*.json` with `node:fs`)
- Modify: `apps/berth/public/whats-new/0.17.0.json` (`"poster": 1.6`)
- Modify: `CONTRIBUTING.md` (« New features » section: the window exists; the notes' `poster`; text one to three sentences), `AGENTS.md` (« not built yet » → built, the `whats-new` window and its capability; `SETTINGS_VERSION` 18 in rule 7), `apps/berth/README.md` (the reused `whats-new` window), `crates/berth-core/README.md` (the `whats_new` module)

- [ ] **Step 1: Write the test**: for each file, `parseNotes(json)` is not null, `notes.version === basename`, `poster` (when present) `>= 0`, and the `video` file named by the newest notes exists.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test -- publicNotes` — Expected: FAIL on the 0.17.0 file only if it lacks a field; otherwise PASS straight away (the test guards future releases). Add the poster.
- [ ] **Step 3: Update the docs** as listed, in their language (CONTRIBUTING and AGENTS in English).
- [ ] **Step 4: Run the Linux gate**: `cargo fmt --all -- --check && cargo test -p berth-core && cargo clippy -p berth-core --all-targets -- -D warnings && pnpm -r exec tsc --noEmit && pnpm exec eslint . && pnpm format:check && pnpm -r test && pnpm exec typedoc` — Expected: all PASS.
- [ ] **Step 5: Commit** `docs: the what's new window is built`.

### Task 8: Check on the owner's Windows

- [ ] **Step 1:** `tools/win/berth-win cargo test --workspace`, then `tools/win/berth-win tauri build --debug`. Expected: PASS, build OK.
- [ ] **Step 2:** With the owner (not unattended): in the `Berth-dev` settings set `"lastSeenVersion": "0.16.0"`, start Berth: the window opens after the bar and the dock, video plays and loops; « Continuer » closes it; restart: no window; the file now holds the running version. Then « Mouvement : Réduit » + `lastSeenVersion` reset: the poster and « Lire ». Then a fullscreen video in a browser on the primary screen while Berth starts: the window waits and opens once it leaves fullscreen. Then Réglages › À propos › « Voir ».
- [ ] **Step 3:** Note the results in the pull request body.
