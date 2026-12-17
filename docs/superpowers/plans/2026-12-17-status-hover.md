# Battery footer and status bubble Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the control center's Batterie module with a one-line footer, and open a Berth bubble under the bar's volume, network or battery pictogram on hover, live while open.

**Architecture:** The footer is a view change only. The bubble is a new non-activating window `status-tip`, built like the dock's `preview` window. The bar view reports which pictogram is under the pointer (stamped, like `dock_hover`). A pure tracker in `berth-core::bar::status_tip` decides open, switch and close. The app module `status_tip` places the window from the view's measured card and shows it. The bubble's view renders the snapshot. The network source also measures while the bubble shows the network (`Core::set_network_watch`), and drops its data when it stops.

**Tech Stack:** Rust (berth-core, Tauri 2 app crate, berth-shell), React 19 + TypeScript, Vitest, Playwright render tools.

**Spec:** `docs/superpowers/specs/2026-12-17-status-hover-design.md` (mockup `docs/mockups/berth-status-hover.html`).

Work on a branch (`feat/status-tip`), never on `main`.

## Global Constraints

- Delays: open after `PREVIEW_OPEN_MS` (400), close `PREVIEW_LEAVE_MS` (250) after the pointer left; reuse those constants from `berth_core::dock`.
- Bubble placement: centred on the pictogram, 6 px (logical) under the bar's bottom, kept 8 px (logical) from the edges of that bar's monitor.
- The bubble window never activates and never takes focus: `focused(false)`, `berth_shell::set_no_activate(handle, true)`, click-through on the whole window, always on top, `skip_taskbar`.
- French copy, exactly: « Volume 30 % », « Son coupé », « Wi-Fi · {nom} », « Wi-Fi », « Par câble », « Réseau inconnu », « Hors ligne », « Aucune connexion », « … », « Batterie 72 % », « Options d'alimentation », rates formatted by the Network widget's `formatRate` (« ↓ 12,4 Mo/s », « ↑ 310,0 Ko/s »).
- Battery state text: `batteryNote` (`apps/berth/src/views/bar/control/battery.ts`), unchanged.
- A new command: function in `src-tauri/src/commands/…`, `generate_handler!` in `main.rs`, the allow-list in `build.rs`, a capability, a method on `intents` in `src/lib/ipc.ts` (apps/berth/AGENTS.md).
- Code, identifiers and doc comments in English; shown text in French. `//!` on every module, `///` on public items, TSDoc on exports.
- `cargo test -p berth` and `berth-shell` do not run on Linux: run `berth-core` tests, Vitest, tsc, ESLint, Prettier, TypeDoc here; the app crate is checked by Windows CI (`ci-windows.yml`).

## Review Focus

1. **The pointer leaves the bar fast** (up off the screen edge, or onto another window) without a `pointerleave` on the pictogram: the bubble must still close within 250 ms. The bar view also reports `null` on the document's `mouseleave` and the window's `blur` (Task 5 test).
2. **A bar on a second monitor with another DPI**: the bubble lands under the hovered pictogram of that bar, at that monitor's scale (Task 2 placement test with scale 1.5 and a monitor at x = 1920).
3. **The battery pictogram near the right screen edge**: the card is pushed left to stay 8 px inside (Task 2 test).
4. **A click within 400 ms of entering a pictogram**: the panel opens and the bubble never appears, even when the timer fires afterwards (Task 2 tracker test: hover, block, tick past 400 → `Keep`).
5. **A Network widget placed while the bubble shows the network, then the bubble closes**: the widget keeps its data; data is dropped only when neither wants it (Task 2 `wants` test, Task 4 source rule).

---

### Task 1: Battery footer in the control center

**Files:**
- Create: `apps/berth/src/views/bar/control/BatteryFoot.tsx`
- Delete: `apps/berth/src/views/bar/control/BatteryModule.tsx`
- Modify: `apps/berth/src/views/bar/control/ControlCenter.tsx` (import and render `BatteryFoot` in place of `BatteryModule`; update the doc comment), `apps/berth/src/views/bar/control/control.css` (remove `.berth-cc-battery`, `.berth-cc-percent`, `.berth-cc-gauge*` and their forced-colors lines; add `.berth-cc-foot*`)
- Test: `apps/berth/src/views/bar/control/ControlCenter.test.tsx`

**Interfaces:**
- Produces: `BatteryFoot({ battery, onClose }: { battery: BatteryView; onClose: (by: ClosedBy) => void })`.

- [ ] **Step 1: Rewrite the battery tests in `ControlCenter.test.tsx`** (replace the meter assertions of #110):
  - `shows the battery footer with its charge and state`: battery `{ percent: 72, charging: false, filling: false, minutesLeft: 190 }` → text « 72 % » and « Sur batterie · environ 3 h 10 »; no element with `role="meter"`.
  - `marks a low battery in the footer`: percent 15, not charging → the state element has `data-low="true"`.
  - `the gear opens the power page and folds the panel`: click the button named « Options d'alimentation » → `send` called with `"open_system_page"` and `intents.openSystemPage("power")`; `onClose` called with `"page"`.
  - `no footer without a battery`: `battery: null` → no « Options d'alimentation » button.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test -- ControlCenter` → the new tests FAIL.
- [ ] **Step 3: Implement `BatteryFoot`**, after the mockup's `.foot` (height 32 px, margin `-2px 2px -4px`, padding `0 4px 0 8px`): `BatteryIcon` (from `../icons`) with `percent`, `charging`, zoom for about 22 × 12, the percent in weight 500, the note (`.berth-cc-note`, `data-low`), then a 32 × 32 `button` with `aria-label="Options d'alimentation"` holding the gear glyph (move `GEAR` from the deleted file). The click does what `openPower` did.
- [ ] **Step 4: Run** `pnpm --filter @berth/app test` and `pnpm -r exec tsc --noEmit` → PASS.
- [ ] **Step 5: Render** `pnpm --filter @berth/app build && node tools/render/bar.cjs target/render-bar dark` and `… light`; look at `cc-*.png` (battery, low, charging, none) and check them against the mockup.
- [ ] **Step 6: Commit** `feat: show the battery as the control center's footer`.

### Task 2: Status bubble decisions in berth-core

**Files:**
- Create: `crates/berth-core/src/bar/status_tip.rs` (tracker, placement, tests in `#[cfg(test)] mod tests`)
- Modify: `crates/berth-core/src/bar/mod.rs` (module docs, `mod status_tip;`, re-exports), `crates/berth-core/src/core/mod.rs` (field `network_watch: bool`, `set_network_watch`, `wants`), `crates/berth-core/src/core/bar_tests.rs` (`wants` test), `crates/berth-core/README.md`

**Interfaces:**
- Produces:
  - `#[serde(rename_all = "camelCase")] pub enum StatusItem { Volume, Network, Battery }` (`Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug`), wire names `"volume"`, `"network"`, `"battery"`.
  - `pub enum TipStep { Keep, Open(StatusItem), Close }`.
  - `#[derive(Default)] pub struct StatusTipTracker` with `hover(&mut self, now: u64, item: Option<StatusItem>) -> TipStep`, `tick(&mut self, now: u64) -> TipStep`, `dismiss(&mut self) -> TipStep`, `block(&mut self, on: bool) -> TipStep`, `deadline(&self) -> Option<u64>`, `open_item(&self) -> Option<StatusItem>`.
  - `pub const TIP_GAP: f64 = 6.0; pub const TIP_EDGE: f64 = 8.0;`
  - `pub fn status_tip_place(anchor_x: i32, strip_bottom: i32, card: (i32, i32), monitor: Rect, scale: f64) -> Rect`: the card's rectangle in physical pixels.
  - `Core::set_network_watch(&mut self, on: bool)`; `Core::wants(&WidgetKind::from_static("network"))` is true while the watch is on.

- [ ] **Step 1: Write the tracker tests** (times in ms):
  - `opens_after_the_rest`: `hover(0, Some(Volume))` → `Keep`; `deadline() == Some(400)`; `tick(399)` → `Keep`; `tick(400)` → `Open(Volume)`.
  - `a_neighbour_switches_at_once`: open on Volume; `hover(500, Some(Network))` → `Open(Network)`.
  - `the_gap_between_pictograms_does_not_close`: open on Volume; `hover(500, None)`; `hover(600, Some(Network))` → `Open(Network)`; `tick(760)` → `Keep`.
  - `leaving_closes_after_the_grace`: open; `hover(500, None)` → `Keep`, `deadline() == Some(750)`; `tick(750)` → `Close`.
  - `leaving_before_the_rest_opens_nothing`: `hover(0, Some(Battery))`, `hover(200, None)`, `tick(400)` → `Keep`.
  - `a_press_closes_and_waits_for_a_new_entry`: open; `dismiss()` → `Close`; `hover(600, Some(Volume))` → `Keep`, `tick(1100)` → `Keep`; `hover(1200, None)`, `hover(1300, Some(Volume))`, `tick(1700)` → `Open(Volume)`.
  - `a_panel_blocks_even_a_pending_bubble` (Review Focus 4): `hover(0, Some(Volume))`; `block(true)` → `Keep`; `tick(500)` → `Keep`; `hover(600, Some(Network))` → `Keep`; `block(false)`; `hover(700, None)`, `hover(800, Some(Network))`, `tick(1200)` → `Open(Network)`.
  - `block_closes_an_open_bubble`: open; `block(true)` → `Close`.
  - `items_use_their_wire_names`: JSON round trip of the three variants.
- [ ] **Step 2: Write the placement tests:**
  - `centred_under_the_pictogram`: anchor 1000, strip bottom 32, card (120, 40), monitor `Rect { x: 0, y: 0, w: 1920, h: 1080 }`, scale 1.0 → `Rect { x: 940, y: 38, w: 120, h: 40 }`.
  - `kept_inside_the_right_edge` (Review Focus 3): anchor 1900, card (160, 40) → x = 1920 − 8 − 160 = 1752.
  - `kept_inside_the_left_edge`: anchor 10 → x = 8.
  - `another_monitor_at_its_own_scale` (Review Focus 2): monitor `x: 1920, w: 2560`, scale 1.5, anchor 4470, strip bottom 48, card (180, 60) → x = 4470 − 90 = 4380 clamped to at most 1920 + 2560 − 12 − 180 = 4288 → x 4288, y = 48 + 9 = 57.
- [ ] **Step 3: Write `the_network_watch_wants_the_network_source`** in `bar_tests.rs`: a fresh core → `wants(network)` false; `set_network_watch(true)` → true; with a network bar widget set and the watch turned off → still true (Review Focus 5).
- [ ] **Step 4: Run** `cargo test -p berth-core status_tip network_watch` → FAIL (does not compile).
- [ ] **Step 5: Implement.** Tracker semantics beyond `PreviewTracker`: an open bubble moves to another item at once; after `dismiss`, `hover(Some)` is ignored until a `hover(None)` (field `ended`); `block(true)` dismisses and ignores everything until `block(false)`, which leaves the tracker ended. Placement: edges `round(TIP_EDGE * scale)`, gap `round(TIP_GAP * scale)`.
- [ ] **Step 6: Run** `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo doc -p berth-core --no-deps` → PASS, no warnings.
- [ ] **Step 7: Commit** `feat: decide when and where the status bubble opens`.

### Task 3: Bubble texts and network exports (TypeScript, pure)

**Files:**
- Create: `apps/berth/src/views/bar/control/tip.ts`, `apps/berth/src/views/bar/control/tip.test.ts`
- Modify: `packages/widgets/src/index.ts` (export `formatRate` from `./network/format`, `parseNetwork` and `type NetworkData` from `./network/parse`), `apps/berth/src/lib/ipc.ts` (types only: `StatusItem`)

**Interfaces:**
- Consumes: `batteryNote` (`./battery`), `formatRate`, `parseNetwork`, `NetworkData` from `@berth/widgets`.
- Produces: `export type StatusItem = "volume" | "network" | "battery"` (in `ipc.ts`); `export interface TipLines { title: string; detail: string | null; rates: { down: string; up: string } | null; low: boolean }`; `export function tipLines(item: StatusItem, status: StatusView, network: NetworkData | null): TipLines | null` (`null` when the item's hardware is absent).

- [ ] **Step 1: Write `tip.test.ts`**, one case per row of the spec's table:
  - volume 30 %, current output « Headphones (GCH Bose) » → `{ title: "Volume 30 %", detail: "Headphones (GCH Bose)", rates: null, low: false }`; muted → title « Son coupé »; no current output → `detail: null`; `volume: null` → `null`.
  - Wi-Fi with data `{ link: "wifi", name: "Maison-5G", down: 12_400_000, up: 310_000, … }` → title « Wi-Fi · Maison-5G », `rates: { down: "↓ 12,4 Mo/s", up: "↑ 310,0 Ko/s" }`, `detail: null`; Wi-Fi, no data yet → title « Wi-Fi », `detail: "…"`, `rates: null`; Wi-Fi with `name: null` → « Wi-Fi ».
  - Wired with name « Réseau 2 » → title « Réseau 2 »; wired without name → « Par câble ».
  - Unknown → « Réseau inconnu » plus rates when there is data.
  - Offline → `{ title: "Hors ligne", detail: "Aucune connexion", rates: null }` even with data.
  - Battery 72 %, 190 min left → `{ title: "Batterie 72 %", detail: "Sur batterie · environ 3 h 10", low: false }`; 15 % on battery → `low: true`; `battery: null` → `null`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test -- tip` → FAIL.
- [ ] **Step 3: Implement `tipLines`** and the exports (TSDoc on each).
- [ ] **Step 4: Run** `pnpm -r test`, `pnpm -r exec tsc --noEmit`, `pnpm exec typedoc` → PASS.
- [ ] **Step 5: Commit** `feat: write the status bubble's lines`.

### Task 4: The status-tip window, its commands and the network watch (Rust app)

**Files:**
- Create: `apps/berth/src-tauri/src/status_tip.rs` (state in a main-thread `thread_local!`, driving the tracker, open, close, ready, block; follow `preview.rs`'s `run`/`arm`/`tick`), `apps/berth/src-tauri/src/status_tip/window.rs` (`LABEL = "status-tip"`, `create`, `url` → `index.html?view=status-tip` with `theme_query`), `apps/berth/src-tauri/src/commands/status_tip.rs`, `apps/berth/src-tauri/capabilities/status-tip.json`
- Modify: `main.rs` (`mod status_tip;`, `generate_handler!`), `build.rs` (allow-list), `capabilities/bar.json` (`allow-bar-status-hover`, `allow-bar-status-dismiss`), `commands/mod.rs`, `dock/report.rs` (make `PointerMessages` `pub(crate)` and re-export it from `dock`, for the bar's order of messages), `panel.rs` (call `status_tip::block(app, true)` when a panel opens and `false` when it closes, beside `set_bar_panel`), `sources/network.rs` (rule below), `sources/publisher.rs` (`pub fn clear(&self)`), `apps/berth/README.md`, `apps/berth/AGENTS.md` (the list of per-window capability files)

**Interfaces:**
- Consumes: Task 2's `StatusItem`, `StatusTipTracker`, `TipStep`, `status_tip_place`, `Core::set_network_watch`; `PREVIEW_OPEN_MS`/`PREVIEW_LEAVE_MS`; `bar::strip_of`, `bar::monitor_of`, `crate::app::monitor_info`, `popup::follow`, `dock::ReportStamp`.
- Produces (wire, camelCase):
  - `bar_status_hover(window, hover: Option<StatusHover>, stamp: ReportStamp)`, `StatusHover { item: StatusItem, center: f64 }`: `center` is the pictogram's centre in logical px from the bar view's left. A non-finite centre counts as `None`.
  - `bar_status_dismiss(window, stamp: ReportStamp)`.
  - `status_tip_content() -> Option<StatusTipContent>` (synchronous, main thread), `StatusTipContent { opening: u32, item: StatusItem }`.
  - `status_tip_ready(opening: u32, card: PanelSize)`: reuse `preview::content::PanelSize` and its `is_valid`.
  - Event `berth://status-tip` carrying a `StatusTipContent`.

- [ ] **Step 1: Write the unit tests** that run on Windows CI, beside the code:
  - `window::tests::a_forced_theme_reaches_the_status_tip_view`: `url(Some("light")) == "index.html?view=status-tip&theme=light"`, `url(None) == "index.html?view=status-tip"`.
  - `commands::allow_list` already fails when a command is not granted: run it after adding the four commands (`every_registered_command_is_allowed_and_granted`).
  - `sources::network::tests::stops_measuring_clears_the_data`: test the pure rule `fn keeps_data(wanted: bool) -> bool` (false → the source calls `publisher.clear()` once when its measuring loop ends).
- [ ] **Step 2: Implement the window** like `preview/window.rs`: owned by `crate::bar::owner`, `transparent`, no decorations, no shadow, `always_on_top(true)`, `skip_taskbar(true)`, `focused(false)`, `visible(false)`, `set_no_activate`, click-through on the whole window, `popup::follow` for the glass, and close requests prevented. Create it lazily at the first opening.
- [ ] **Step 3: Implement the flow:**
  - `bar_status_hover` posts to the main thread.
  - The message counts if its bar's `PointerMessages` takes the stamp. The anchor is `strip.rect.x + round(center * scale)`, with `scale` the bar window's `scale_factor()`.
  - The tracker's `Open(item)` takes a new opening number, emits `berth://status-tip`, and sets `core.set_network_watch(item == Network)` through `app::intent`.
  - `status_tip_ready` for the current opening places the window, every time it comes (a repeat for the same opening re-places a card whose size changed): card = `status_tip_place(anchor, strip bottom, card × scale, monitor rect, scale)`, window = card plus the shadow margin of `preview_window_margin(glass)`. It then shows the window without activating it.
  - `Close` hides the window, takes an opening number, and turns the network watch off.
  - Nothing opens while `berth_shell::primary_button_down()`.
- [ ] **Step 4: Network source rule:**
  - When `publisher.wanted()` turns false and the loop exits, call `publisher.clear()`. It drops the kind's data with `clear_widget_data` and publishes the snapshot.
  - A restart already samples first and publishes only after a full step. Keep that.
- [ ] **Step 5: Run the Linux checks:** `cargo fmt --all -- --check` and `pnpm exec eslint .`. Then push the branch and wait for `ci-windows.yml` to pass `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Do not claim the app crate tested otherwise.
- [ ] **Step 6: Commit** `feat: open the status bubble's window from the bar`.

### Task 5: Bar hover reports and the bubble's view

**Files:**
- Create: `apps/berth/src/views/bar/useStatusHover.ts`, `apps/berth/src/views/bar/useStatusHover.test.tsx`, `apps/berth/src/views/statusTip/StatusTipWindow.tsx`, `apps/berth/src/views/statusTip/StatusTipWindow.test.tsx`, `apps/berth/src/views/statusTip/statusTip.css`
- Modify: `apps/berth/src/views/bar/Status.tsx` (wrap each pictogram in `<span data-status-item="volume|network|battery">`, wire the hook; the button's name, click and keys unchanged), `apps/berth/src/App.tsx` (`view === "status-tip"` → `<StatusTipWindow />`), `apps/berth/src/lib/ipc.ts` (`StatusHover`, `StatusTipContent`, intents `barStatusHover(hover: StatusHover | null, stamp: ReportStamp)`, `barStatusDismiss(stamp: ReportStamp)`, `statusTipContent(): Promise<StatusTipContent | null>`, `statusTipReady(opening: number, card: { width: number; height: number })`)

**Interfaces:**
- Consumes: Task 3's `tipLines`, `StatusItem`; Task 4's commands and event; `nextStamp` from `../dock/stamp`; `useSnapshot`, `useRoot*`, `useGlass(POPUP_GLASS_EVENT, intents.popupGlass)`, `usePopupMotion` (as `PreviewWindow` uses them).
- Produces: `useStatusHover(): { onPointerOver, onPointerOut, onPointerDown }` handlers for the status group.

- [ ] **Step 1: Write `useStatusHover.test.tsx`** (jsdom, `send` mocked):
  - Entering the network span sends `bar_status_hover` with `{ item: "network", center }`. `center` is the span's `getBoundingClientRect()` centre x.
  - Moving between two spans sends the second item. The gap between spans sends `null`.
  - Leaving the group sends `null`.
  - A `pointerdown` sends `bar_status_dismiss`.
  - Review Focus 1: a `mouseleave` on `document.documentElement` and a window `blur` each send `null`.
  - Every message carries an increasing `seq` from one `nextStamp` count.
  - The same item reported twice in a row sends once.
- [ ] **Step 2: Write `StatusTipWindow.test.tsx`:**
  - With content `{ opening: 3, item: "battery" }` and a snapshot at 15 % on battery: the card shows « Batterie 15 % » and a line with `data-low="true"`. `statusTipReady` is called once with opening 3 and the card's size.
  - A second content with the same opening sends no second ready.
  - Network with no `widgets.network` → « … ». Then a snapshot with network data → the two rates. The card's measured size changes (mock `getBoundingClientRect`), so `statusTipReady` is sent again for opening 3 with the new size. A snapshot that leaves the size alone sends nothing.
  - Item `volume` with `volume: null` → renders nothing and sends no ready.
- [ ] **Step 3: Run** `pnpm --filter @berth/app test -- useStatusHover StatusTipWindow` → FAIL.
- [ ] **Step 4: Implement.**
  - The view listens for `berth://status-tip`, then reads `statusTipContent()` once its listener stands (as `PreviewWindow` does), renders `tipLines`, and reports the card size in a layout effect.
  - A snapshot change that alters the card's size sends `statusTipReady` again for the same opening, so Rust re-places it. Rust accepts a repeat ready for the current opening.
  - CSS after the mockup's `.tip`: padding `7px 12px 8px`, radius 12, `.berth-panel` material, line 1 weight 500 and 18 px, line 2 12 px in `--at-ink2`, rates two spans 12 px apart at `min-width: 9.5ch`, tabular numbers, low in `--at-coral`.
- [ ] **Step 5: Run** `pnpm -r test`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm format:check`, `pnpm exec typedoc` → PASS.
- [ ] **Step 6: Commit** `feat: report the bar's status hover and draw the bubble`.

### Task 6: Render tool and docs

**Files:**
- Create: `tools/render/status-tip.cjs` (mock the Tauri bridge as `bar.cjs` does; render `index.html?view=status-tip` for: volume, muted, Wi-Fi with rates, Wi-Fi pending « … », wired, offline, battery, low battery; dark and light)
- Modify: `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (the bar's status section: the footer and the bubble, linking the new spec and mockup), `CHANGELOG.md` is not touched (release-version writes it)

- [ ] **Step 1: Run** `pnpm --filter @berth/app build && node tools/render/status-tip.cjs target/render-tip`. Check each PNG against the mockup's bubbles: spacing, weights, the coral low line, the rates' columns.
- [ ] **Step 2: Update the shell spec** with two bullets under the status button: the battery footer, and the bubble with its delays and contents.
- [ ] **Step 3: Commit** `docs: describe the status bubble and render it`.
- [ ] **Step 4: Open the PR** with `.github/pull_request_template.md`. List what ran on Linux, what Windows CI ran, and that the owner's check on the release is still to come (bubble without focus, placement per screen, rates moving and stopping).
