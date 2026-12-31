# Widget Surfaces, Lot 4 (Installed Widgets in the Top Bar) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement your tasks. Steps use checkbox (`- [ ]`) syntax for tracking. The coordinator (Pim) gives each task through `ledge task`; do only the tasks given to you.

**Goal:** An installed widget shows one line in the top bar, on every screen, even without a tile, and a frozen view never stops the bar.

**Architecture:** The view's `bar` function runs in one hidden window, `bar-host`, which holds one frame per widget chosen for the bar, whatever the number of screens. It returns a description, not HTML. Rust reads it with `berth-core`, keeps the last good line and puts it in the snapshot; the bars, their editor, their menu and the settings draw it with Berth's own components. The frames live in the host document and by the rules built for the settings preview (lot 2).

**Tech Stack:** Rust, Tauri 2, WebView2, React, Vitest. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-31-widget-surfaces-design.md`, § 2, « Contrainte pour l'aperçu et la barre » in § 3, and « Compatibilité ». Mockup, the reference for layout and copy: `docs/mockups/berth-widget-page.html`, screens « Réglages » (switch, « Barre » in the preview) and « Bureau et barre ».

## Two parts, each delivered alone

| Part | Brings | Needs | Done when |
|---|---|---|---|
| A (tasks 1 to 7) | the line, in the bar, its editor, its menu and the settings | lot 2 | the countdown is in the bar of each screen, without a tile |
| B (tasks 8, 9) | the program's data in the line, and its menu entries | A, and part A of lot 3 | the PowerShell example is in the bar, without a tile, and a menu entry reaches its program |

`format` is 5 for both. A Berth that has part A without lot 3 still refuses `program` by its name.

## Global Constraints

- **A bar never frames a view.** Its page only draws what Rust read. The same goes for the menu, the editor and the settings page.
- **What a view returns is data, never HTML.** Text is drawn as text, an icon as the path of an `<svg>`, checked by the rule of the manifest's `icon`.
- `frame-src` is never widened: `bar-host` is narrowed to `'self'`, and each host document inside it to one widget (ADR 0022).
- A frame is removed only once its view answered or its process ended (`frameLife.ts`). Leaving never ends a healthy process: the widget's tiles share it.
- The hidden window exists only while an installed widget needs it. It never shows, never takes the focus, and is in no taskbar nor Alt+Tab.
- A widget of format 1 to 4 works unchanged. `SETTINGS_VERSION` does not change: `barWidgets` already holds any widget id.
- `berth-core`: no Windows, no Tauri. `unsafe` and Win32 only in `berth-shell`. A command validates, calls, returns.
- French on screen, English in code. Commits: Conventional Commits, no scope, ending with the `Co-Authored-By` line your session gives you. No push, merge or release. No company name, host or e-mail.

## Review Focus

- `bar` never returns: the bar, its clock and the other widgets go on; the widget says it can be loaded again (tasks 4, 7).
- A **tile** of the same widget freezes: its process is ended, and the bar's frame dies with it although it did nothing wrong. The bar must not keep an old line as if it were true (tasks 3, 4, 5).
- `bar` returns a new line twenty times a second: every window gets the snapshot, so this must stay at one a second (task 2).
- The snapshot is published for another reason while a line has `flash: true`: it does not flash again (tasks 2, 5).
- The widget leaves the bar while its view is frozen: no process stays behind, and the hidden window goes (tasks 3, 4).
- Two screens, then one is unplugged: still one frame, and the line stays (task 3).

## Corrections after review

They take precedence over the tasks below.

- **Branch.** Lot 4 starts from `feat/widget-programs-rust`, so lot 3 is there and `program` is known: every « if lot 3 is not merged » falls. The Rust side works on `feat/widget-bar-rust`, the views on `feat/widget-bar-vues`; Pim merges both.
- **Task 1.** The memory is measured with `MemoryUsageTargetLevel` normal and « Low ». Pim gives the numbers to the owner before task 3 starts. The ADR says that a widget in the bar without a tile costs a process of its own.
- **Tasks 1 and 4, idle.** No ping once a second in `bar` mode. The host sends `bar`, waits 5 s at most for the answer, then nothing until the next minute, setting or data. A view that freezes in between is seen at the next call. If task 1 shows slowed timers, Rust sends the minute and the deadline, never a beat each second. Test: no message between two calls.
- **Task 2, flash.** `Hidden` then `Shown` with `flash: true` counts; `Waiting` then `Shown` does not.
- **Task 3, stop.** `stop.rs` ends a widget's process for a tile, for the preview and for the bar. When at least one process ended, it calls `bar_stopped(kind)` at once and tells `bar-host`, which removes its frame. Tests: ended by a tile, ended by the preview.
- **Task 3, the host page dies.** WebView2 reports that the process of `bar-host` failed: every line goes back to `Waiting` and the window is made again, with a growing delay when it fails again.
- **Task 3, `external_bar_read`** returns `Result<Option<BarLine>, BadLine>`: `null` and a refused line are not the same for the settings.
- **Which view gave the line.** `external_bar_line(widget, revision, attempt, line)` and `external_bar_bad(widget, revision, attempt, why)`: the host page sends back the `revision` and the `attempt` of the frame that spoke, and `Core::set_bar_line` answers `NotWanted` when either changed. `attempt` also grows when a widget comes back in the bar or is agreed to again. The line held back by the limit of one a second is dropped when the view changes. Test: a line of revision 1 that comes after revision 2 leaves `Waiting`.
- **Texts of a line.** A `text`, `badge`, `title`, `label` or `hint` that is blank, or that holds an invisible or direction character (the rule of `program.rs`), is refused. `null` in an optional field is read as absent. A line is never logged, not even through `Debug`.
- **Task 5** needs task 2, and the signature of `external_bar_reload` from task 3. The bar keeps the last `flashes` it saw of each widget above what is mounted: it flashes when the count grew since, never for the window's first snapshot. Tests: `Hidden` then `Shown` with `flash` flashes once; a bar opened on a line already shown does not.
- **Task 8.** The views listen to `berth://external-data` with `lib/listenHere.ts` and check `widget`. The cost of three programs that each change their line every second is measured; if the snapshot weighs, the lines of all widgets leave together, once a second at most.

## The line, as Berth reads it

`berth-core` alone decides. Unknown fields are ignored.

| Field | Rule |
|---|---|
| the value returned | an object, or `null`: nothing to show, the widget leaves the bar until the next line |
| `parts` | 1 to 8 parts |
| a part | exactly one of `icon`, `text` or `badge` |
| `text`, `badge` | 1 to 200 characters |
| `icon` | the rule of the manifest's `icon`, 2 KiB at most |
| `tone` | `normal` (default), `soft`, `accent`, `success`, `warning`, `error` |
| `strong`, `shrink` | `true` or `false`, on a `text` only |
| `title` | optional, 1 to 200 characters |
| `flash` | optional, `true` or `false` |
| `menu` | optional, 12 entries at most; dropped, not refused, when the widget has no program |
| a menu entry | `label`, 1 to 200 characters, and `action`, 1 to 64, required; `payload`, `icon` and `disabled` optional |
| the whole | 16 KiB of JSON at most |

One wrong value refuses the whole line, and the last good one stays.

| What happens | What the bar shows |
|---|---|
| no line yet, a folder just changed, or (lot 3) no agreement | the widget's icon and name, in secondary ink |
| a good line | the line |
| `null` | nothing, separator included; the editor still shows its icon and name |
| a wrong value, or `bar` throws | the last good line; without one, the icon and the name |
| the view is stuck, or its process was ended | the icon and the name, and « Recharger » in its menu |
| the folder is in error, or the widget is uninstalled | nothing; its place in the bar is kept for its return |

## What is refused in the manifest, and what is said

| Manifest | Line shown |
|---|---|
| `format` 6 or more | Ce widget demande une version plus récente de Berth. |
| `bar` below format 5 | widget.json : « bar » demande « "format": 5 ». |
| `bar` is not an object, or `hint` is absent, blank or over 40 characters | widget.json : « bar » n’est pas valide. |

`bar` declared while `view.js` exports no such function is not seen by the manifest: the widget shows its icon and name, and the log says why.

## Who does what, and in which order

| Task | Owner | Needs |
|---|---|---|
| 1 | Dev-Rust | nothing; Pim runs it on Windows |
| 2 | Dev-Rust | nothing |
| 3 | Dev-Rust | 1, 2 |
| 4 | Dev-Vues | 2's and 3's interfaces |
| 5 | Dev-Vues | 2 |
| 6 | Dev-Vues | 4, 5, and 2's command `external_bar_read` |
| 7 | Dev-Rust, guide by Dev-Vues | 3 to 6; Pim runs the trial |
| 8 | Dev-Rust | 7, lot 3 part A |
| 9 | Dev-Vues, trial by Dev-Rust | 8 |

Tasks 1 and 2 can go together, then 5 beside 3. The snapshot fixture changes in task 2, with its TypeScript types and guards, so Vitest stays green at every commit.

---

## Part A: the line

### Task 1: Prove the hidden window

A page never shown may have its timers slowed down by Chromium, to one a minute after a while. Pings go out each second (`FrameHost.tsx`), so a frozen view could go unseen for minutes. Nothing in the repository says what WebView2 does here. This is measured before anything is built on it.

**Files:**
- Create: `tools/win-test/trial/bar-host.ps1`, and a small page used by the trial alone

- [ ] **Step 1: Measure** on a GitHub runner, in a window built with `.visible(false)` and never shown, over 12 minutes: `document.visibilityState`, the time between two `setInterval` of 1 s, whether a sandboxed frame inside a host document loads and answers, and whether `stop_frame_process` finds it there.
- [ ] **Step 2: Measure the memory** of that window with one frame, by the private bytes of the WebView2 processes before and after.
- [ ] **Step 3: Write** the numbers in the task's result. Expected: the ticks stay within 2 s of each other. **If they do not**, the pings and the minute come from Rust, by one event a second sent to `bar-host` while it exists; tasks 3 and 4 take that form and nothing else changes. **If the frame does not run at all**, stop and tell Pim: the hidden window is the ground of this plan.
- [ ] **Step 4: Commit** `test: measure a view in a hidden window`.

### Task 2: Read the line and keep it

**Files:**
- Create: `crates/berth-core/src/external/bar.rs` and its tests
- Modify: `external/{manifest.rs,manifest/tests.rs,mod.rs}`, `core/{mod.rs,external.rs}`, `snapshot.rs`, `tests/fixtures/snapshot.json`, `packages/widgets/src/{snapshot.ts,externalGuards.ts,index.ts}`

**Interfaces:**
- Produces:
  - `Manifest.bar: Option<BarSpec>`, `struct BarSpec { hint: String }`; `FORMAT` is 5. If lot 3 is not merged, `ManifestError::NeedsFormat` takes its form here: `{ field: &'static str, format: u64 }`
  - `enum Tone { Normal, Soft, Accent, Success, Warning, Error }`; lot 3's `InfoLine` uses the same one
  - `enum BarPart { Icon { icon, tone }, Text { text, tone, strong, shrink }, Badge { badge, tone } }`, `struct BarEntry { label, action, payload: Value, icon: Option<String>, disabled: bool }`, `struct BarLine { parts: Vec<BarPart>, title: Option<String>, menu: Vec<BarEntry> }`
  - `bar::read(value: &Value) -> Result<Option<Read>, BadLine>`, `struct Read { line: BarLine, flash: bool }`; `None` is « nothing to show ». `BadLine { field: &'static str }` names the field, never its content
  - `enum BarState { Waiting, Shown(BarLine), Hidden, Stopped }`
  - `Core::set_bar_line(&mut self, kind: &WidgetKind, value: &Value) -> Result<bool, BarError>`, whether the snapshot changed; `BarError` is `BadLine`, or `NotWanted` for a widget not in the bar
  - `Core::bar_stopped(&mut self, kind)`, `Core::bar_reload(&mut self, kind)`, back to `Waiting`
  - `Core::bar_views(&self) -> Vec<WidgetKind>`: installed, without error, declaring `bar`, and in `bar_widgets`, in bar order
  - in the snapshot, `ExternalView.bar: Option<ExternalBar { hint, state, flashes: u32, attempt: u32 }>`; `attempt` counts the reloads asked for
- [ ] **Step 1: Write the failing tests:**
  - each rule of « The line, as Berth reads it », at its limit and one past it, characters counted rather than bytes; a part with two of `icon`, `text` and `badge`, or none; `strong` on an icon; an icon with a letter that is not a path's;
  - the table of the manifest, word for word, at format none, 1, 4 and 5; `bar` no longer « demande une version plus récente »;
  - a wrong line keeps the last good one; without one, `Waiting` stays; `null` then a good line shows it;
  - `flashes` grows by one when a line with `flash: true` **differs** from the one before, and not when the same line comes again each minute, nor after `Waiting`: a bar that opens does not flash;
  - an equal line changes nothing (`Ok(false)`), so no snapshot goes out;
  - new files (`revision`), an uninstall or leaving the bar forget the line; coming back starts at `Waiting`; a folder in error is not in `bar_views`, nor one named as a widget of Berth;
  - `menu` is empty for a widget without a program;
  - nothing of a line is in the serialized settings.
- [ ] **Step 2: Run** `cargo test -p berth-core`. Expected: FAIL to compile. **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p berth-core`, clippy, fmt, Vitest and `tsc`. Expected: PASS. **Commit** `feat: read the line a widget gives the top bar`.

### Task 3: The hidden window and its commands

**Files:**
- Create: `apps/berth/src-tauri/src/external/bar_host.rs`, `capabilities/bar-host.json`, `src/commands/external_bar.rs`
- Modify: `external/{mod.rs,stop.rs}`, `main.rs`, `build.rs`, `grants.rs`, `publish.rs`, `capabilities/{panel,settings}.json`

**Interfaces:**
- Consumes: tasks 1, 2.
- Produces:
  - window `external-bar` (not `bar-…`, the label of the bars; `index.html?view=bar-host`), made at the first widget `bar_views` returns, never shown
  - `external-bar` alone: `external_bar_line(widget: String, revision: u32, attempt: u32, line: Value)`, `external_bar_bad(widget: String, revision: u32, attempt: u32, why: "threw" | "noBar" | "tooLarge")`, `external_stop_bar(widget: String, revision: u32, attempt: u32)`, `external_bar_idle()` (no frame is left: Rust destroys the window if `bar_views` is still empty)
  - `panel` alone: `external_bar_reload(widget: String)`
  - `settings` alone: `external_bar_read(widget: String, line: Value) -> Option<BarLine>`, which checks and keeps nothing
- [ ] **Step 1: Write the failing tests:**
  - one line a second and widget reaches the core; a faster view keeps its last one, and it does arrive; two widgets do not slow each other down;
  - a wrong line is logged by its field and widget, once until a good one comes, and never with its text;
  - `external_stop_bar` calls `bar_stopped` once the process is gone or could not be ended, and accepts a widget in error or uninstalled, as `external_stop_preview` does; it refuses a widget of Berth;
  - the window goes only when the host said it is idle **and** no widget needs it; a widget added in between keeps it;
  - `grants.rs`: each command belongs to its window alone; `external-bar` has no other command than these four and `get_snapshot`.
- [ ] **Step 2: Implement.** The window is made and removed after the core's lock is released, on the main thread, as the tiles are. A failure to make it is logged and the bars go on.
- [ ] **Step 3: Check** with clippy for Windows from Linux; Pim runs `cargo test --workspace` on Windows. Expected: PASS. **Commit** `feat: host the bar's views in a hidden window`.

### Task 4: Run `bar` in the frame

**Files:**
- Create: `apps/berth/src/views/host/{HostedFrame.tsx,useHostedFrame.ts}` (moved out of `views/settings/preview/InstalledPreview.tsx`), `views/barHost/BarHost.tsx`, and tests
- Modify: `views/settings/preview/{InstalledPreview.tsx,PreviewHost.tsx,hostMessages.ts}`, `views/widget/FrameHost.tsx`, `src-tauri/frame/{frame.js,frame.test.js}`, `App.tsx`, `lib/ipc.ts`

**Interfaces:**
- Consumes: task 3's commands.
- Produces:
  - `useHostedFrame({ widget, wanted, message, stop, onGone })`: the life of a host document and its view, as `PreviewFrame` has it today (greeting, reload, drop, stop). The preview and `BarHost` both use it; the preview's behaviour and tests do not change
  - the show message takes `surface: { kind: "tile", size } | { kind: "bar" }`; the host document answers `{ type: "line", line }` and `{ type: "bad", why }`
  - in the frame, `{ type: "bar", now, settings, data }` to the view and `{ type: "line", line }` back. A frame given `bar` never calls `render`, and the reverse
- [ ] **Step 1: Write the failing tests:**
  - `frame.js` calls `bar` with `now`, `settings` and `data`, also when it is `async`; it throws, rejects, returns a function (which `postMessage` cannot copy) or does not exist: `bad`, with its reason, and the frame stays alive. A module that does not load is a `failed` view, as for a tile;
  - `bar` runs at the start, at each minute, and when a setting changes; not when the theme, the accent or the transparency does;
  - a line over 16 KiB of JSON stops at the host page, as « tooLarge »; messages beyond 20 a second are dropped, as today;
  - one frame per widget of the bar, none for a widget that left, is in error or is Berth's; the order in the bar changes: no frame is made again;
  - each way out with a view that does not answer: taken out of the bar, uninstalled, folder in error, new files. The process is ended, then the frame goes;
  - stuck: `external_stop_bar`, then no new frame until `attempt` or `revision` changes; the process ended by a tile of the same widget takes the same way, and is not tried in a loop;
  - with no frame left, `external_bar_idle` is sent once.
- [ ] **Step 2: Move** the hook with the preview's tests green, and commit it alone: `refactor: share the life of a hosted view`.
- [ ] **Step 3: Implement** the rest, then run Vitest, `tsc`, eslint and prettier. Expected: PASS. **Commit** `feat: run a widget's bar function`.

### Task 5: Draw it in the bar, its menu and its editor

**Files:**
- Create: `apps/berth/src/views/bar/ExternalLine.tsx`, `externalLine.css`, and tests
- Modify: `lib/manifests.ts`, `views/bar/{BarWidgets.tsx,edit/BarChips.tsx,edit/BarEditDrawer.tsx,menus/BarWidgetMenu.tsx}`, `views/panel/content.tsx`, `lib/ipc.ts`, `tools/render/bar.cjs`

**Interfaces:**
- Consumes: task 2's snapshot, task 3's `external_bar_reload`.
- Produces: `manifestOf(external)` gives `Bar`, `barHint` and `barHidden` when the widget declares `bar`; `barManifestsIn(snapshot)`, Berth's widgets, then the installed ones. The bar, its editor, its menu and the settings ask these two and no longer the registry, so an installed widget is treated as the others.
- [ ] **Step 1: Write the failing tests:**
  - each part, tone, `strong` and `shrink`; `<b>` in a text shows as these letters; `title` is the tooltip; the button's name is the widget's and its description the line's texts;
  - `Waiting` and `Stopped`: icon and name in secondary ink; `Hidden`: nothing, no stray separator, and the open menu closes;
  - a line is one row, 360 px wide at most at 100 %: `shrink` texts give way first, then the others, and an icon or a badge is never cut in two;
  - `flashes` grows: one flash of 300 ms as Ledge's; not on mounting, not with « Animations » reduced, not when another field changes;
  - menu: header with the hint; « Recharger » when stopped; « Réglages de Compte à rebours… » opens its page with its settings lit; then « Modifier la barre… » and « Retirer de la barre ». Berth's widgets with a page take the same label;
  - editor: an installed widget not in the bar is offered with its hint; it is added, moved and removed as the others; a widget that is hidden, in error or uninstalled does not lose its place when the others move.
- [ ] **Step 2: Implement.** `soft` is `--at-ink2`, `accent` is `--at-coral`, the others `--success`, `--warning` and `--danger-text`. `warning` colours an icon or a badge; on a text it stays `--at-ink`, because the colour is hard to read at 13 px on a light theme (`docs/external-widgets.md`). The rest is checked in the renders, over light and dark, at 0 and 100 % of transparency.
- [ ] **Step 3: Run** Vitest, `tsc`, eslint and prettier; render `tools/render/bar.cjs` with a long line, a stopped one, a flash, the menu and the editor, light and dark, and compare with the mockup. Expected: PASS. **Commit** `feat: show installed widgets in the top bar`.

### Task 6: The settings

**Files:**
- Modify: `views/settings/pages/widget/{Display.tsx,Preview.tsx,WidgetRow.tsx}`, `views/settings/pages/BarWidgetsGroup.tsx`, `views/settings/{summaries.ts,preview/InstalledPreview.tsx}`, `tools/render/settings.cjs`

- [ ] **Step 1: Write the failing tests:**
  - « Dans la barre du haut » on the page of an installed widget that declares `bar`, with its hint under the label; Berth's own show theirs too, as in the mockup;
  - « Barre » after the sizes of the preview, for a widget with a bar view: a strip as high as the bar, in the bar's look, over the same background; Berth's widgets by their component, an installed one by its own preview frame with `surface: { kind: "bar" }`, read by `external_bar_read`. Before its first line, its icon and name; `null`: « Rien à montrer pour le moment. »;
  - the preview's line is not the bar's: nothing is added to the bar, and leaving stops it as a tile's preview;
  - the page « Barre du haut » and the summaries count and list installed widgets, without those in error;
  - the list says « 1 tuile · dans la barre » for an installed widget.
- [ ] **Step 2: Implement, run** the checks of task 5 and compare with the mockup. Expected: PASS. **Commit** `feat: put an installed widget in the bar from its page`.

### Task 7: Prove and record part A

**Files:**
- Create: `docs/recette/2026-12-31-widget-bar.md`
- Modify: `tools/win-test/external-trial.ps1`, `tools/win-test/{hostile,calm}/`, `examples/widgets/compte-a-rebours/{widget.json,view.js}`, `docs/external-widgets.md`, `docs/adr/0022-external-widgets.md`, `AGENTS.md`, `apps/berth/{README,AGENTS}.md`, `crates/berth-core/README.md`

The trial runs on a GitHub runner only, by Pim. A check that did not run fails it.

- [ ] **Step 1: Add the phase** (Dev-Rust), without any tile placed at first:
  - the calm widget's line is in the bar; a setting changed, it follows;
  - the hostile `bar` never returns: within 10 s its process is gone, the bar's clock keeps the time and its menus open; « Recharger » starts it again;
  - a tile of the same widget freezes: the bar's line leaves with it, and the other widgets' lines stay;
  - it sends lines without end, a line of 1 MiB and one with HTML: Berth's memory grows by less than 50 MiB and no element of the view is in the bar;
  - taken out of the bar while frozen, then uninstalled: no process of the widget and no `external-bar` window after 40 s;
  - two bars are not possible on the runner: one frame for two screens is left to the acceptance list.
- [ ] **Step 2: Write** the guide (Dev-Vues): `bar` in the manifest, the function, the table of the line, when it is called, what shows when it fails, « `null` : rien à dire », and that it runs in a copy of its own, without the variables of the tiles. The countdown gives a line, moves to format 5 and gets a new version. `tests/examples_guide.rs` parses the new manifest; a Vitest test runs the example's `bar` and has the line checked against the same limits.
- [ ] **Step 3: Write** the ADR: why one hidden window, why Rust reads the line, the numbers of task 1. And the French acceptance list: two screens, one unplugged, a full screen window, 125 and 150 %, « Sans fond », reduced animations, sleep, logon, editor, a long line beside Ledge and Musique.
- [ ] **Step 4: Run** every Linux command that CI runs; Pim runs the Windows suite and the trial. Expected: PASS; paste the counts. **Commit** `feat: prove and describe widgets in the top bar`. The coordinator has the whole branch reviewed and asks the owner before any push. Part A can be delivered.

---

## Part B: the program's data and menu

### Task 8: Data in, actions out

**Files:**
- Modify: `apps/berth/src-tauri/src/external/{program/mod.rs,bar_host.rs}`, `commands/{program.rs,external_bar.rs}`, `crates/berth-core/src/external/wire.rs`, `core/external.rs`, `capabilities/{bar-host,panel}.json`, `grants.rs`

**Interfaces:**
- Consumes: lot 3's `Life`, `external-data` and action queue.
- Produces:
  - being in the bar is a reason to run: `Event::Wanted` without a tile, `Unwanted` when the last reason goes
  - `external-bar` alone: `external_bar_data(widget: String) -> Option<Value>`; the event `external-data`, which carries the widget's id, also goes to `external-bar` for the widgets of `bar_views` only
  - `panel` alone: `external_bar_action(widget: String, action: String, payload: Value)`; `wire::action` takes `from: Origin`, `Tile` or `Bar`
  - `Core::bar_views` leaves out a widget that waits for an agreement; its state stays `Waiting`
- [ ] **Step 1: Write the failing tests:**
  - in the bar without a tile, the program starts once allowed; taken out, it stops after 10 s, unless a tile or its page keeps it;
  - without an agreement, or once withdrawn: no frame, no data, no line;
  - `bar` is called when the data changes, and never gets another widget's (two widgets that each run a program);
  - the action's limits are lot 3's: 64 KiB, 32 waiting, 10 s; an entry `disabled`, or an action the last line does not offer, is refused; the program answers with an error: the widget's log has it, without the payload;
  - the program stopped after five failures: the last data stays for the view, as for a tile;
  - wrong lines go to the widget's own log, no longer to Berth's.
- [ ] **Step 2: Implement, run** the checks of task 3. Expected: PASS. **Commit** `feat: give the bar a program's data and actions`.

### Task 9: The menu, and the proof

**Files:**
- Modify: `views/bar/menus/BarWidgetMenu.tsx`, `views/barHost/BarHost.tsx`, `lib/{manifests.ts,ipc.ts}`, `examples/widgets/disque`, `tools/win-test/trial/program.ps1`, the guide, the ADR and the acceptance list

- [ ] **Step 1: Write the failing tests:** the line's entries come first, with their icon at the end, `disabled` ones greyed; choosing one closes the menu and sends its action and payload; the menu follows a new line while it is open, and the focus stays on the entry of the same label and action; « Autoriser… » when an agreement is missing opens the widget's page; « Relancer » after five failures; the preview's « Barre » gets the data but sends nothing.
- [ ] **Step 2: Add to the trial** (Dev-Rust): the example is in the bar without a tile and shows the free space; its menu entry reaches the program with `from: "bar"`; Berth killed, no process is left after 2 s.
- [ ] **Step 3: Run** every Linux command that CI runs; Pim runs the Windows suite and the trial. Expected: PASS. **Commit** `feat: let a widget's bar menu reach its program`. The coordinator has the whole branch reviewed and asks the owner before any push.

## Decisions taken here

The spec leaves these to the builder. They are listed so that a reviewer can object before the code.

- **One hidden window** rather than a frame in each bar. With three screens, a frame in each bar would run the function three times, could show three different lines, and would die with a screen that is unplugged. The menu and the editor are in other windows and need the line anyway.
- **The line goes through the snapshot,** like the data of Berth's own widgets. A view never receives the snapshot, so a widget cannot read another's line. In part B the payload of the menu entries is in it too: the guide says to put no secret there.
- **One line a second,** as `docs/widgets.md` asks of Berth's sources.

## Choices for the owner

**Settled on 2026-12-31: about 49 MB of memory is accepted while an imported widget is in the bar, and nothing otherwise.** Task 3 may start. Measured on Windows: 46.7 MiB for one widget, 100.2 MiB for three, and the « Low » memory level saves nothing, so it is not used. The owner keeps one process per widget, without a limit on their number; the settings of the bar say the cost: « Chaque widget importé dans la barre prend environ 30 Mo de mémoire, et le premier environ 50 Mo. » (task 6).

**Settled on 2026-12-31: the owner agreed to the three recommendations.** The 360 px stay to be confirmed on a render.

1. **What the bar shows when the view froze.** *Recommended:* the widget's icon and name, greyed, and « Recharger » in its menu. An old line such as « il y a 2 min » would be false and nobody would know. Other way: keep the last line, as the spec says of a wrong value (tasks 2, 5).
2. **How wide a widget's line may be.** *Recommended:* 360 px at most, so that one widget cannot push the others away; what is too long is cut with « … ». Other way: as wide as there is room (task 5).
3. **Two deliveries, A then B, or one.** *Recommended:* two. Part A does not need the programs of lot 3 and can come before them. Other way: one delivery, after lot 3.
