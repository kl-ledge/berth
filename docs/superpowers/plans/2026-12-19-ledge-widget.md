# Widget Ledge Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A `ledge` widget for Berth: a top-bar view (variant B « qui t'attend ») and a tile in three sizes, fed by a Rust source that reads the local Ledge daemon, every click opening the session in Ledge Desktop.

**Architecture:** A Rust source `sources/ledge/` (pure model + daemon link) publishes a small display state into `snapshot.widgets.ledge`. The TS widget `packages/widgets/src/ledge/` parses it and renders the tile, the bar item and the bar menu. Opening goes through the source actions `open` / `open-app`, which launch `ledge-desktop.exe --open`.

**Tech Stack:** Rust (tungstenite already a dependency, `berth_shell::launch`), React 19 + TypeScript, vitest + Testing Library.

**Spec:** `docs/superpowers/specs/2026-12-19-ledge-widget-design.md`. Mockup: https://claude.ai/artifact/3izEw6Q1Wdmr7Jen4zjZdZ. Contract: `docs/widgets.md`.

## Global Constraints

- No change to Ledge (daemon, Desktop, notch). Only what Ledge already offers.
- Kind `ledge`; sizes `["small", "wide", "large"]`; user strings in French, code and comments in English; TSDoc on every export.
- No network and no Tauri under `packages/widgets/src`; time from `now`.
- Published value ≤ 64 KiB: at most 20 sessions, `question` cut to 120 characters.
- Daemon: `ws://127.0.0.1:47831`, header `Authorization: Bearer <token>`, no `Origin`. Token read with `wsl.exe --exec sh -c 'cat "${LEDGE_HOME:-$HOME/.ledge}/token"'`, hidden window (`CREATE_NO_WINDOW`), never logged.
- Ledge Desktop: `%LOCALAPPDATA%\Ledge Desktop\ledge-desktop.exe`; open a session with `--open {"kind":"session","id":"<qualified id>"}`; qualified id = `local:` + percent-encoding of the daemon id (same as `encodeURIComponent`).
- No answering from Berth, no new session, no tile menu of its own, no notification or sound.
- Offline retry every 30 s.

## Review Focus

- Daemon stops while Berth runs → state goes `offline` within one retry, the tile says « Ledge ne répond pas », the bar too; it comes back by itself. (Task 4 test `link_drop_publishes_offline`.)
- A session id with characters that need encoding (`:`, `/`, space) → the `--open` id is encoded exactly once. (Task 3 test `qualified_id_encodes_once`.)
- An OpenRig run with many seats → none appears; « À toi » only shows non-seat waits. (Task 3 test `rig_seats_are_left_out`.)
- More than 20 sessions or a 2 000-character question → value stays small, waits are kept first. (Task 3 test `caps_at_twenty_waits_first`.)
- Someone without Ledge (Berth is public) → bar shows nothing, tile says « Ledge n'est pas installé », no error logged in a loop. (Task 2 test `absent_bar_is_hidden`, Task 4 `missing_exe_is_absent_once`.)

---

### Task 1: Data type and parser

**Files:**
- Create: `packages/widgets/src/ledge/parse.ts`
- Test: `packages/widgets/src/ledge/parse.test.ts`

**Interfaces:**
- Produces:
  ```ts
  export type LedgeStatus = "waiting" | "working" | "idle";
  export interface LedgeSession { id: string; name: string; tool: string; project: string; status: LedgeStatus; question: string | null; since: string /* ISO */ }
  export interface LedgeData { state: "ok" | "offline" | "absent"; sessions: LedgeSession[] }
  export function parseLedge(raw: unknown): LedgeData | null;
  export function waiting(data: LedgeData): LedgeSession[]; // status === "waiting", order kept
  export function sinceLabel(since: string, now: Date): string; // « 4 min », « 2 h », « 3 j », « à l'instant » under 1 min
  ```

- [ ] **Step 1: Write failing tests** — `parseLedge` returns `null` for `undefined`, a non-object, an unknown `state`, a session missing `id`; keeps a valid value as is; drops a session with an unknown `status` but keeps the others. `sinceLabel("2026-12-19T10:00:00Z", new Date("2026-12-19T10:04:30Z"))` is `"4 min"`; 30 s → `"à l'instant"`; 2 h 10 → `"2 h"`; 3 days → `"3 j"`. `waiting` returns only waits, in input order.
- [ ] **Step 2: Run** `pnpm --filter @berth/widgets test -- ledge/parse` — FAIL (module missing).
- [ ] **Step 3: Implement** in `parse.ts`, using the guards of `guardBasics.ts` like `network/parse.ts`.
- [ ] **Step 4: Run** the same command — PASS.
- [ ] **Step 5: Commit** `feat: parse the ledge widget data`

### Task 2: Tile, bar item, bar menu, manifest

**Files:**
- Create: `packages/widgets/src/ledge/Ledge.tsx`, `LedgeBar.tsx`, `manifest.ts`
- Modify: `packages/widgets/src/registry.ts` (one `entry(ledgeManifest),` line + import)
- Test: `packages/widgets/src/ledge/Ledge.test.tsx`, `LedgeBar.test.tsx`

**Interfaces:**
- Consumes: Task 1 types, `waiting`, `sinceLabel`.
- Produces: `ledgeManifest: WidgetManifest<LedgeData | null>`, `ledgeBarMenu(data: LedgeData | null): BarMenuEntry[]`. Source actions used: `send("open", { id })`; bar menu actions `open` (payload `{ id }`) and `open-app` (no payload).

Copy and layout follow the mockup board « Tuile » (and « Barre du haut », variant B). Colours from Berth tokens: wait = `var(--at-coral)`, working = blue, idle = green (the ones `system`/`network` use).

- [ ] **Step 1: Write failing tile tests** (`Ledge.test.tsx`, fixture: Nova waiting « Fusionner feat/lot-4 ? » since 4 min, Iris waiting 12 min, Otto working, Max working, Lu idle):
  - small: shows `"2"` and `"t'attendent"`; with no wait shows `"3"` and `"au travail, personne n'attend"`.
  - wide: first row is Nova with `"4 min"`; at most 3 rows, the third ends with `"+2"` when 5 sessions.
  - large: `"À toi · 2"`, a card per wait with the question, exactly one button named `"Ouvrir"` per card, no `"Oui"`/`"Non"` anywhere.
  - clicking a row or « Ouvrir » calls `send("open", { id: "local:nova" })` (render inside a `WidgetActionsContext.Provider` with a spy).
  - `state: "offline"`: `"Ledge ne répond pas"` and a button `"Démarrer Ledge"` calling `send("open-app")`.
  - `state: "absent"`: `"Ledge n'est pas installé"`, no button.
  - `data === null`: renders `"…"` without throwing.
- [ ] **Step 2: Write failing bar tests** (`LedgeBar.test.tsx`):
  - with waits: shows `"Nova"`, `"Fusionner feat/lot-4 ?"` and `"+1"`.
  - calm: `"3"` and `"au travail"`; offline: `"Ledge ne répond pas"`.
  - `absent_bar_is_hidden`: `ledgeManifest.barHidden!({ state: "absent", sessions: [] })` is `true`; `false` for `ok` and `offline`.
  - `ledgeBarMenu` with 2 waits returns `[{label:"Nova · Fusionner feat/lot-4 ?", action:"open", payload:{id:"local:nova"}, glyph:ARROW}, {label:"Iris · …", …}, {label:"Ouvrir Ledge", action:"open-app"}]`; with `null` returns `[]`; offline returns only « Ouvrir Ledge ».
  - flash: rerendering with a new waiting id adds the class `ledge-flash` to the item once; rerendering with the same ids does not.
- [ ] **Step 3: Run** `pnpm --filter @berth/widgets test -- ledge` — FAIL.
- [ ] **Step 4: Implement** `Ledge({ size, data, now })` (rows are `<button>`), `LedgeBar({ data, now })` with `BarItem` + `BarText` (`maxWidth: 220`) and the flash (track previous waiting ids in a ref; 300 ms coral background; none under `prefers-reduced-motion: reduce`), and `manifest.ts`: `name: "Ledge"`, `description: "Les sessions d'agents Ledge : qui travaille, qui t'attend."`, `source: () => "Daemon Ledge (WSL)"`, `barHint: "Sessions d'agents"`, `select: (s) => parseLedge(s.widgets.ledge)`, `parse: parseLedge`, `barHidden: (d) => d?.state === "absent"`, `barMenu: ledgeBarMenu`, no `menu`. Register it.
- [ ] **Step 5: Run** `pnpm --filter @berth/widgets test` — all PASS, including `registry.test.tsx` (renders every size on the empty fixture).
- [ ] **Step 6: Commit** `feat: add the ledge widget tile and bar view`

### Task 3: Rust model (pure)

**Files:**
- Create: `apps/berth/src-tauri/src/sources/ledge/mod.rs` (module root, `pub mod model; pub mod link;` and the `Source` impl of Task 4), `apps/berth/src-tauri/src/sources/ledge/model.rs`
- Test: `#[cfg(test)]` in `model.rs`

**Interfaces:**
- Produces:
  ```rust
  pub struct Model { /* sessions by daemon id, first-seen wait instants */ }
  impl Model {
      pub fn new() -> Self;
      /// Applies one daemon message (text JSON); returns whether the view changed. Unknown types are ignored.
      pub fn apply(&mut self, message: &str, now: &str /* RFC 3339 UTC, from the caller */) -> bool;
      /// Forgets first-seen instants (after a reconnect a wait falls back to lastActivityAt).
      pub fn reset(&mut self);
      /// The value to publish: {"state":"ok","sessions":[…]} per the spec's shape.
      pub fn view(&self) -> serde_json::Value;
  }
  pub fn qualified_id(raw: &str) -> String;
  pub fn state_only(state: &str) -> serde_json::Value; // {"state":"offline"|"absent","sessions":[]}
  ```
  Berth has no date crate: keep times as the RFC 3339 strings the daemon sends (they sort as text); the caller passes `now` already formatted (a small `utc_now_rfc3339()` in `link.rs` from `SystemTime`). No new dependency.

- [ ] **Step 1: Write failing tests:**
  - `snapshot_maps_states`: a `snapshot` with sessions in `working`, `waiting_permission` (pending.text « Lancer pnpm test ? »), `idle`, `exited`, `error` → view has 3 sessions, statuses `working`/`waiting`/`idle`, question `"Lancer pnpm test ?"` for the wait and `null` otherwise.
  - `waits_first_oldest_first`: two waits seen at 10:00 and 10:05 then a working session → order: 10:00 wait, 10:05 wait, working.
  - `rig_seats_are_left_out`: a waiting session with `"rig":{"seat":"dev@r","name":"r"}` is absent from the view.
  - `updated_and_removed`: `session.updated` replaces by id, `session.removed` deletes; `apply` returns `true` then `false` for an identical update.
  - `caps_at_twenty_waits_first`: 25 sessions of which 3 waits → 20 in the view, the 3 waits included; a 2 000-character `pending.text` comes out at ≤ 120 characters ending with `…`.
  - `qualified_id_encodes_once`: `qualified_id("a:b/c d")` is `"local:a%3Ab%2Fc%20d"`; `qualified_id("nova")` is `"local:nova"`.
  - `reset_falls_back_to_last_activity`: after `reset()` a wait's `since` is its `lastActivityAt`.
  - `unknown_messages_ignored`: `usage.state` → `false`, view unchanged.
- [ ] **Step 2: Run** `cargo test -p berth ledge::model` (Windows, per `docs/widgets.md`) — FAIL.
- [ ] **Step 3: Implement** `model.rs` with `serde_json::Value` reads (no copy of Ledge's schema; read only `id, name, label?, tool, project, state, pending.text, rig, lastActivityAt`). Displayed `name` = `label` when present, else `name`. Percent-encode like `encodeURIComponent` (unreserved: `A-Z a-z 0-9 - _ . ! ~ * ' ( )`).
- [ ] **Step 4: Run** the same command — PASS.
- [ ] **Step 5: Commit** `feat: model the ledge daemon sessions`

### Task 4: Daemon link, source, actions

**Files:**
- Create: `apps/berth/src-tauri/src/sources/ledge/link.rs`
- Modify: `apps/berth/src-tauri/src/sources/ledge/mod.rs` (`LedgeSource`), `apps/berth/src-tauri/src/sources/mod.rs` (`Arc::new(ledge::LedgeSource::new()),` in `all()`)
- Test: `#[cfg(test)]` in `link.rs` and `mod.rs`

**Interfaces:**
- Consumes: Task 3 `Model`, `state_only`, `qualified_id` (already qualified ids arrive from the widget).
- Produces:
  ```rust
  pub fn desktop_exe() -> Option<std::path::PathBuf>; // %LOCALAPPDATA%\Ledge Desktop\ledge-desktop.exe if it exists
  pub fn read_token() -> Result<String, LinkError>;   // wsl.exe, hidden window, trimmed
  pub fn open_args(id: Option<&str>) -> String;        // "" or `--open "{\"kind\":\"session\",\"id\":\"…\"}"`, quoted for ShellExecute
  pub enum LinkError { NoWsl, NoToken, Refused, Io(std::io::Error) }
  pub struct LedgeSource { /* Mutex<Model>, last state */ }
  ```
  Actions: `action(_, "open", {"id": string})` and `bar_action("open", {"id"})` → launch `desktop_exe()` with `open_args(Some(id))`; `"open-app"` → `open_args(None)`; launch with `berth_shell::launch(&Launch::Command { exe, parameters })`; an unknown action or a missing exe → `Err`.

- [ ] **Step 1: Write failing tests:**
  - `open_args_quotes_the_target`: `open_args(Some("local:a%3Ab"))` equals `--open "{\"kind\":\"session\",\"id\":\"local:a%3Ab\"}"`; `open_args(None)` is `""`.
  - `open_rejects_a_missing_id`: `action(tile, "open", json!({}))` is `Err`.
  - `missing_exe_is_absent_once`: with `desktop_exe` injected to `None` (pass a closure or trait into a `run_once` helper), one cycle publishes `state_only("absent")` and logs at most once per state change.
  - `link_drop_publishes_offline`: a helper `cycle(connect: impl FnOnce() -> Result<…>)` that gets `Err(Refused)` publishes `state_only("offline")` and returns the 30 s retry delay.
- [ ] **Step 2: Run** `cargo test -p berth ledge` (Windows) — FAIL.
- [ ] **Step 3: Implement** `link.rs` (token via `std::process::Command` + `creation_flags(CREATE_NO_WINDOW)`; WebSocket via `tungstenite::client::IntoClientRequest` with `AUTHORIZATION` header, as `mercedes_socket.rs` builds its request; read timeout so `wanted()` is rechecked about every second) and `LedgeSource::run`: loop `wait_wanted()` → if no exe publish absent and sleep 30 s → read token (fail = absent) → connect (fail = offline, sleep 30 s) → `model.reset()`, read messages, `publish(model.view())` when `apply` returns `true` (the publisher already keeps one publication per second) → on drop publish offline and retry in 30 s. Stop reading when `wanted()` goes false.
- [ ] **Step 4: Run** `cargo test -p berth` (Windows) — PASS, including `every_source_kind_is_a_valid_unique_kind_with_a_manifest`.
- [ ] **Step 5: Commit** `feat: feed the ledge widget from the local daemon`

### Task 5: Renders, docs, gate

**Files:**
- Modify: `tools/render/shot.cjs` (inject `snapshot.widgets.ledge` states `waiting`, `calm`, `offline`, `absent`), `tools/render/bar.cjs` (`bar-ledge-waiting`, `bar-ledge-calm`, `menu-ledge-waiting`), `docs/widgets.md` (one line: Ledge in the list of widgets with a source, if such a list exists), `CHANGELOG.md` (unreleased: « Widget Ledge »)

- [ ] **Step 1:** Add the states with the Task 2 fixture data.
- [ ] **Step 2: Run** `node tools/render/shot.cjs out dark 100 ledge waiting` (and the other states, plus `light`) — PNGs written, compared by eye with the mockup.
- [ ] **Step 3: Run** `tools/check.sh` on Windows (or at least `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm -r test`) — all green; say in the PR what could not run.
- [ ] **Step 4: Commit** `docs: render and document the ledge widget`
- [ ] **Step 5:** Live check on the owner's PC with Ledge running: a real wait shows in the bar within a second, a click opens it in Ledge Desktop; stop the daemon → « Ledge ne répond pas » within 30 s. PR only after the owner's go; Lyssaen reviews before merge.
