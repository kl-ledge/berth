# Motion lot A — surfaces that open from their origin, and the new placement preview — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Berth's menus, panels and dock previews enter from the point that called them and leave in one short movement, every animation obeys `data-motion` (full / reduced / none), and the drag's placement preview becomes an accent frame (2 px stroke, 12 % fill, no glass) that appears in 160 ms.

**Architecture:** berth-core gets a pure `motion` module: the spec's durations and curves (the Rust mirror of `tokens.css`, pinned by a shared JSON fixture), the motion level, a cubic-bezier easing and a tween with rectangle helpers. The app gets one frame ticker (`frames.rs`, DWM-paced, like `dock/slide.rs`) and a popup show/leave protocol (`popup/motion.rs`): Rust tells a popup view when its window is shown (with the anchor), and when it must leave; the view plays its CSS out-animation and reports the end; Rust hides at the latest after 160 ms, at once under `none`. Views share one hook (`lib/popupMotion.ts`) and one stylesheet (`styles/motion.css`). berth-shell gets a layered-window `AccentFrame` that paints the frame with per-pixel alpha (`UpdateLayeredWindow`), replacing the plate's solid fill.

**Tech Stack:** Rust (berth-core, berth-shell, Tauri 2 app), React 19 + TypeScript, CSS, vitest, cargo test via `tools/win/berth-win`.

**Spec:** `docs/superpowers/specs/2026-12-16-motion-menus-settings-design.md`, « Niveaux de mouvement », « Durées et courbes », lot A §1–6. Mockups: `docs/mockups/motion-menus/Main.dc.html` (keyframes `pop`, `pop-out`, `rise`, `ghost`, `day`, `fade-in`, `fade-out`, the `.m-full` / `.m-reduced` / `.m-none` rules), `Spec.dc.html` (table of durations).

**Base:** `feat/customization` with the revision plan (`docs/superpowers/plans/2026-12-16-customization-revision.md`) done through R6. This plan assumes R2 (popups, search and settings wear the tiles' `--translucent-fill`, no `--popup-*` token), R3 (accent on hover/selection/focus) and R5 (readable switches) are committed. Files this plan touches that R2–R6 also touch are named in each task; build on their stated outcome, do not restore what they removed.

## Global Constraints

- Every animation keys off `data-motion` on the window root (`lib/motion.ts`), never `prefers-reduced-motion`; `apps/berth/src/lib/motion.css.test.ts` covers every stylesheet this plan adds or edits. The spec's table is the law: `full` moves and fades, `reduced` only fades in 150 ms (no cascade, no movement, Rust windows jump), `none` is instant.
- An animation never delays an action: the click acts at once (state, foreground, the bar's pressed button), the animation only dresses. Rust hides a leaving popup at the latest 160 ms after it asked it to leave; under `none` it hides at once.
- No `SetWindowRgn` on a Berth window to follow an animation. No new window takes the focus.
- `unsafe` and Win32 only in `crates/berth-shell`; `berth-core` has no Windows, Tauri or network. A new Tauri command: handler, `main.rs` `generate_handler!`, `build.rs` allow-list, a permission in each capability of the windows that call it, `intents` in `apps/berth/src/lib/ipc.ts`; `commands/allow_list.rs` must pass.
- No settings change and no snapshot change in this lot (`SETTINGS_VERSION` stays 16).
- French UI strings, English code and docs; rustdoc on every public Rust item (`//!` on every module), TSDoc on every TS export. Files around 300 lines; split before going over. `panel/opening.rs` (391) is already over: add only the one field Task 7 names.
- Conventional Commits, no scope, ending with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Never claim a Windows test ran unless it ran through `tools/win/berth-win`. The full gate at the end of each task: Linux `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `pnpm -r exec tsc --noEmit`, `pnpm -r test`, `pnpm exec eslint .`, `pnpm format:check`; Windows `tools/win/berth-win cargo test --workspace` and `tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings`. One heavy suite at a time.
- Never start the app, never take screenshots, never push, outside the two controller tasks (1 and 13), which need the owner's go for the bench.

## Review Focus

1. A popup asked to leave and reopened before 160 ms (a second right-click on another tile, ← → between bar menus, the pointer moving to another dock app) is never hidden by the first leave's deadline or by a late `popup_out_done` — tested in Task 6 (`a_show_during_a_leave_cancels_it`, `a_late_done_hides_nothing`).
2. Under `none` nothing waits: Rust hides at once, the view removes the panel at once — tested in Task 6 (`none_hides_at_once`) and Task 9 (`under none Escape takes the panel off at once`).
3. A card is measured without any transform (`before` phase: opacity only), so the window is fitted to the card's real size and the dock preview's pictures land on their boxes — tested in Task 8 and Task 9.
4. The placement frame wears no glass at any Transparence, is the accent of the theme in force, and never takes a click or the focus — tested in Task 10 (window styles) and Task 11 (`the_frame_is_the_accent_of_the_worn_theme`).
5. The Rust mirror and `tokens.css` cannot drift: both are compared with `crates/berth-core/tests/fixtures/motion-tokens.json` — Task 2 and Task 3.

## Interfaces reused by lots B–E

These are the contract later lots build on; names and signatures are fixed here.

**berth-core** (`crates/berth-core/src/motion/`, `pub mod motion` in `lib.rs`):

```rust
// motion/mod.rs
pub enum MotionLevel { Full, Reduced, None }            // Debug, Clone, Copy, PartialEq, Eq
pub fn motion_level(choice: Motion, system_animations: Option<bool>) -> MotionLevel;
pub const DUR_POP_MS: u32 = 200;    pub const DUR_OUT_MS: u32 = 120;    pub const DUR_GHOST_MS: u32 = 160;
pub const DUR_RISE_MS: u32 = 260;   pub const DUR_RESIZE_MS: u32 = 260; pub const DUR_BORN_MS: u32 = 420;
pub const DUR_HALO_MS: u32 = 700;   pub const DUR_PLACE_MS: u32 = 240;  pub const DUR_FADE_MS: u32 = 150;
pub const DUR_DAY_MS: u32 = 220;    pub const CASCADE_DAY_MS: u32 = 12; pub const CASCADE_CARD_MS: u32 = 50;
pub const OUT_DEADLINE_MS: u32 = 160;
pub const FRAME_STROKE_PX: f64 = 2.0; pub const FRAME_RADIUS_PX: f64 = 14.0; pub const FRAME_FILL_PCT: u8 = 12;
pub fn tokens() -> Vec<(&'static str, String)>;          // CSS name → CSS value, the fixture's content
// motion/curve.rs
pub struct CubicBezier { pub x1: f64, pub y1: f64, pub x2: f64, pub y2: f64 } // Debug, Clone, Copy, PartialEq
impl CubicBezier { pub const fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self;
                   pub fn ease(&self, x: f64) -> f64;     // x clamped to [0, 1]; y may leave [0, 1] (pop, born)
                   pub fn css(&self) -> String; }         // "cubic-bezier(.34, 1.3, .64, 1)"
pub const EASE_OUT_SOFT: CubicBezier; // (.2, .8, .2, 1)
pub const EASE_IN_SOFT: CubicBezier;  // (.5, 0, .9, .5)
pub const EASE_POP: CubicBezier;      // (.34, 1.3, .64, 1)
pub const EASE_BORN: CubicBezier;     // (.2, .9, .25, 1.2)
pub const EASE_OUT: CubicBezier;      // (0, 0, .58, 1), CSS `ease-out`
pub const EASE_IN: CubicBezier;       // (.42, 0, 1, 1), CSS `ease-in`
// motion/tween.rs
pub struct Tween { pub duration_ms: u32, pub delay_ms: u32, pub curve: CubicBezier } // Debug, Clone, Copy, PartialEq
impl Tween { pub const fn new(duration_ms: u32, curve: CubicBezier) -> Tween;   // delay 0
             pub const fn delayed(self, delay_ms: u32) -> Tween;
             pub fn at(&self, elapsed_ms: f64) -> f64;     // 0 before the delay, curve after, exactly 1 once done
             pub fn done(&self, elapsed_ms: f64) -> bool; } // elapsed ≥ delay + duration
pub fn lerp(from: f64, to: f64, k: f64) -> f64;
pub fn lerp_rect(from: Rect, to: Rect, k: f64) -> Rect;              // each field rounded (f64::round)
pub fn scale_about_center(rect: Rect, scale: f64) -> Rect;
pub fn cascade_delay_ms(index: u32, step_ms: u32, level: MotionLevel) -> u32; // index × step under Full, else 0
```

**App crate** (`apps/berth/src-tauri/src/`):

```rust
// motion.rs
pub fn level(app: &AppHandle) -> MotionLevel;   // settings' Motion + berth_shell::animations_enabled(); never call holding the core lock
// frames.rs — the one frame loop (DWM-paced thread posting to the main thread)
pub fn animate(app: &AppHandle, key: &'static str, step: impl FnMut(&AppHandle, f64) -> bool + 'static);
                                                // step(app, elapsed_ms since this key started); false ends it; same key replaces
pub fn stop(key: &'static str);                 // main thread only
pub fn ticking() -> bool;                       // main thread only; whether the frame thread runs
                                                // animate drops the animation without a step when the frame thread can't start;
                                                // callers set their final state (check ticking() right after animate)
// popup.rs (+ popup/motion.rs; shown, leave, out_done live in popup/leave.rs, re-exported from popup)
pub const POPUP_SHOWN_EVENT: &str = "berth://popup-shown";   // payload PopupShown
pub const POPUP_OUT_EVENT: &str = "berth://popup-out";       // payload: token u32
#[derive(Serialize)] #[serde(rename_all = "camelCase")]
pub struct PopupShown { pub x: i32, pub y: i32 }  // the anchor, physical px from the window's top-left, clamped inside it
pub fn shown(app: &AppHandle, label: &str, key: Option<u32>, anchor: (i32, i32), window: (i32, i32, i32, i32));
pub fn leave(app: &AppHandle, label: &str);       // hides now, or asks the view to leave and hides ≤ OUT_DEADLINE_MS
pub fn out_done(app: &AppHandle, label: &str, token: u32);
pub fn leaving(label: &str) -> bool;
// command (commands/menu.rs, beside popup_glass): popup_out_done(window: WebviewWindow, token: u32)
```

**berth-shell** (`crates/berth-shell/src/accent_frame.rs`, `accent_frame/paint.rs`):

```rust
pub const TITLE: &str = "Berth placement";        // re-exported as ACCENT_FRAME_TITLE
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameStyle { pub rgb: [u8; 3], pub stroke_px: i32, pub radius_px: i32, pub fill_alpha: u8 }
impl FrameStyle { pub fn at_scale(rgb: [u8; 3], dpi_scale: f64) -> FrameStyle; } // stroke round(2·s) ≥ 1, radius round(14·s), fill 31 (12 %)
pub fn paint_frame(width: i32, height: i32, style: FrameStyle) -> Vec<u32>;      // premultiplied BGRA, rows top to bottom
pub struct AccentFrame { .. }                     // !Send, dropping it destroys the window
impl AccentFrame { pub fn open() -> io::Result<AccentFrame>;
                   pub fn handle(&self) -> WindowHandle;
                   pub fn show_below(&self, rect: (i32, i32, i32, i32), style: FrameStyle, opacity: u8, above: WindowHandle) -> io::Result<()>; }
```

**Views** (`apps/berth/src/`):

- Tokens in `styles/tokens.css` (Berth block at the end): `--ease-out-soft`, `--ease-in-soft`, `--ease-pop`, `--ease-born`, `--dur-pop`, `--dur-out`, `--dur-ghost`, `--dur-rise`, `--dur-resize`, `--dur-born`, `--dur-halo`, `--dur-place`, `--dur-fade`, `--dur-day`, `--cascade-day`, `--cascade-card`, `--frame-stroke`, `--frame-radius`, `--frame-fill`.
- `styles/motion.css`: keyframes `berth-pop-in`, `berth-pop-out`, `berth-rise-in`, `berth-sink-out`, `berth-fade-in`, `berth-fade-out`, `berth-day-in`, `berth-card-rise`; the popup phase rules on `[data-popup-phase]` / `[data-popup-from]`; the class `.berth-accent-frame` (lots D and E draw the same frame in CSS with it).
- `lib/popupMotion.ts`: `POPUP_SHOWN_EVENT`, `POPUP_OUT_EVENT`, `type PopupPhase = "before" | "in" | "out"`, `type PopupFrom = "pop" | "rise"`, `cardOrigin(...)`, `OUT_ANIMATIONS`, `usePopupMotion(...)` (signature in Task 8). Lot C's widget menu and gallery, lot D's bar widget menu and drawer use it as is.

---

### Task 1: Measure the glass around a moving card (controller, bench)

Spec lot A §6. Run by the controller with the owner's go (the bench drives the owner's screen). Nothing is committed but the ADR text.

**Files:**
- Modify: `docs/adr/0004-translucent-surfaces.md` (new section « Motion lot A (2026-12-16): glass around a moving popup »)
- Temporary, never committed: a probe stylesheet `apps/berth/src/styles/probe-motion.css` imported from `apps/berth/src/main.tsx`

- [ ] **Step 1: Probe build.** On a scratch commit-less working tree state, add `probe-motion.css` holding the entrance's first frame still, so a capture sees the worst frame: `.berth-menu, .berth-panel-window .berth-panel, .berth-preview { transform: translateY(-8px) scale(.95); transform-origin: 14px 0; }` then a second variant `{ opacity: .5; transform: none; }` (the fade alone). Import it last in `main.tsx`. `tools/win/berth-win tauri build --debug`.
- [ ] **Step 2: Bench.** `bt idle 120` must answer « inactif depuis … » before each action. With `tools/win/berth-win run`, for Transparence 0, 50 and 100, in the dark theme then the light theme: open the Berth menu (click on the logo), the control center, and the dock previews (hover an app with two windows); capture each with the transform variant, then with the opacity variant. Look at the band between the card's edge and the window's edge: is the blur (or the bare backdrop) visible outside the card? Record per case « déborde » / « ne déborde pas », and for the opacity variant whether the blurred rectangle shows at full strength under the half-transparent card.
- [ ] **Step 3: Revert the probe.** `git status` shows no change but the ADR. `tools/win/berth-win stop`, then the same debug exe with `--restore`.
- [ ] **Step 4: Decide and record** in ADR 0004: the 2 × 3 × 3 table, the method, and the decision, one of exactly two words used by Task 4: **`GLASS_MOVES=no`** (the blur shows around a scaled card at 50 or 100: above Transparence 0, entrance and exit keep only the fade) or **`GLASS_MOVES=yes`** (it never shows: the movement stays at every Transparence). Note the opacity-variant finding under « Not decided here » if the blur shows at full strength under a fading card (a fade cannot hide DWM's backdrop; only an owner decision could drop the fade under glass).
- [ ] **Step 5: Commit** `docs: record whether the glass shows around a moving popup`.

### Task 2: Motion tokens, curves and tweens in berth-core

**Files:**
- Create: `crates/berth-core/src/motion/mod.rs`, `crates/berth-core/src/motion/curve.rs`, `crates/berth-core/src/motion/tween.rs`
- Modify: `crates/berth-core/src/lib.rs` (`pub mod motion;`), `crates/berth-core/README.md` (one line for `motion`)
- Create: `crates/berth-core/tests/motion_tokens_fixture.rs`, `crates/berth-core/tests/fixtures/motion-tokens.json` (written by the test with `BERTH_BLESS=1`)

**Interfaces:** Produces everything listed under « berth-core » above. `motion_level`: `Motion::System` → `Full` when `system_animations` is `Some(true)` or `None` (Windows' default is on, as `dock/slide.rs::animate` reads it), `Reduced` when `Some(false)`; `Motion::Reduced` → `Reduced`; `Motion::None` → `None`. `tokens()` returns, in this order: `--ease-out-soft`, `--ease-in-soft`, `--ease-pop`, `--ease-born` (their `css()`), `--dur-pop` `200ms`, `--dur-out` `120ms`, `--dur-ghost` `160ms`, `--dur-rise` `260ms`, `--dur-resize` `260ms`, `--dur-born` `420ms`, `--dur-halo` `700ms`, `--dur-place` `240ms`, `--dur-fade` `150ms`, `--dur-day` `220ms`, `--cascade-day` `12ms`, `--cascade-card` `50ms`, `--frame-stroke` `2px`, `--frame-radius` `14px`, `--frame-fill` `12%`. `scale_about_center`: `w' = round(w·s)`, `h' = round(h·s)`, `x' = x + round((w − w') / 2)`, `y' = y + round((h − h') / 2)`. `ease` solves `x(t) = x` by Newton's method (8 iterations) with a bisection fallback (tolerance 1e-6), then returns `y(t)`.

- [ ] **Step 1: Failing tests.** In `curve.rs`: `css_drops_the_leading_zero` (`EASE_POP.css() == "cubic-bezier(.34, 1.3, .64, 1)"`, `EASE_IN_SOFT.css() == "cubic-bezier(.5, 0, .9, .5)"`); `the_ends_are_fixed` (every constant: `ease(0.0) == 0.0`, `ease(1.0) == 1.0` within 1e-9); `a_straight_curve_is_the_identity` (`CubicBezier::new(0.0, 0.0, 1.0, 1.0).ease(0.3)` = 0.3 ± 1e-6); `pop_overshoots` (`EASE_POP.ease(0.6) > 1.0`); `ease_in_soft_starts_slow` (`EASE_IN_SOFT.ease(0.5) < 0.25`); `ease_out_soft_is_monotonic` (100 samples, non-decreasing); `input_outside_is_clamped` (`ease(-1.0) == 0.0`, `ease(2.0) == 1.0`). In `tween.rs`: `a_tween_waits_for_its_delay` (`Tween::new(200, EASE_POP).delayed(50)`: `at(40.0) == 0.0`, `done(249.0)` false, `done(250.0)` true, `at(250.0) == 1.0`); `lerp_rect_rounds_each_field` (from (0,0,100,100) to (10,20,200,300) at 0.5 → (5,10,150,200)); `scale_about_center_keeps_the_center` ((100,100,1000,500) at 0.94 → (130,115,940,470)); `cascade_only_under_full` (`cascade_delay_ms(3, 50, Full) == 150`, `Reduced` and `None` → 0). In `mod.rs`: `motion_level_follows_the_table` (the five cases above); `tokens_are_the_spec_values` (`tokens()` contains `("--dur-pop", "200ms")`, `("--dur-out", "120ms")`, `("--frame-fill", "12%")`, `("--ease-born", "cubic-bezier(.2, .9, .25, 1.2)")`, 19 entries). Fixture test `motion_tokens_match_fixture` on the pattern of `tests/sky_labels_fixture.rs` (a JSON object, pretty, `\n` at the end).
- [ ] **Step 2: Run** `cargo test -p berth-core motion` — FAIL (module missing).
- [ ] **Step 3: Implement**; `//!` on each module says what it is for and that it reads no clock and moves no window. Bless the fixture: `BERTH_BLESS=1 cargo test -p berth-core --test motion_tokens_fixture`, review the JSON by eye against the spec's table.
- [ ] **Step 4: Run** `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo doc -p berth-core --no-deps` — PASS, no warning.
- [ ] **Step 5: Commit** `feat: give berth-core the motion tokens, curves and tweens`.

### Task 3: The motion tokens in CSS, pinned to the Rust mirror

**Files:**
- Modify: `apps/berth/src/styles/tokens.css` (a block at the end of the file, after the shared scales block, headed `/* Berth motion (spec 2026-12-16, lot A): mirrored in berth-core::motion, pinned by crates/berth-core/tests/fixtures/motion-tokens.json. */`; it sets every token of `tokens()`, so `--dur-pop` becomes 200 ms there — the scales block's 260 ms stays above it, untouched, as copied from the design system)
- Create: `apps/berth/src/styles/tokens.motion.test.ts`

- [ ] **Step 1: Failing test.** `tokens.motion.test.ts` imports `tokens.css?inline` and the fixture (`../../../../crates/berth-core/tests/fixtures/motion-tokens.json`, as `packages/widgets/src/weather/labels.test.ts` does), takes the text after the « Berth motion » comment, and for each fixture entry expects `${name}: ${value};` with whitespace collapsed. Second test: no token of the fixture is set twice in that block.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/styles` — FAIL.
- [ ] **Step 3: Implement** the block (one declaration per line).
- [ ] **Step 4: Run** the same, then the full gate (Linux part) — PASS.
- [ ] **Step 5: Commit** `feat: put the motion tokens in the stylesheet`.

### Task 4: The popup motion stylesheet

Spec « Niveaux de mouvement », lot A §1–4; mockup keyframes in `Main.dc.html:30-35`.

**Files:**
- Create: `apps/berth/src/styles/motion.css` (imported in `apps/berth/src/main.tsx` right after `berth.css`)
- Modify: `apps/berth/src/views/bar/control/slider.css` (gauge transition), `apps/berth/src/lib/motion.css.test.ts`

**Interfaces:**
- The popup card is `.berth-menu` (menu window), `.berth-panel` (panel window), `.berth-preview` (preview window), always the direct child of the element that carries `data-popup-phase` and `data-popup-from` (Task 9 puts them there). Its anchor is `transform-origin: var(--popup-ox, 50%) var(--popup-oy, 0)`, set by the hook (Task 8).
- Keyframes (spec values): `berth-pop-in { from { opacity: 0; transform: translateY(-8px) scale(.95) } }`, `berth-pop-out { to { opacity: 0; transform: translateY(-4px) scale(.97) } }`, `berth-rise-in { from { opacity: 0; transform: translateY(12px) scale(.96) } }`, `berth-sink-out { to { opacity: 0; transform: translateY(4px) scale(.97) } }` (the exit of what rose from the dock goes back toward it), `berth-fade-in { from { opacity: 0 } }`, `berth-fade-out { to { opacity: 0 } }`, `berth-day-in { from { opacity: 0; transform: translateY(4px) } }`, `berth-card-rise { from { opacity: 0; transform: translateY(12px) scale(.96) } }`.
- Rules:
  - `full`, phase `in`: `pop` → `berth-pop-in var(--dur-pop) var(--ease-pop) both`; `rise` → `berth-rise-in var(--dur-pop) var(--ease-pop) both`; the preview card (`.berth-preview`) → `berth-fade-in var(--dur-fade) ease-out both`, and each `.berth-preview-card` → `berth-card-rise var(--dur-rise) var(--ease-pop) both` delayed `calc(var(--i, 0) * var(--cascade-card))`; each `.berth-clock-day` → `berth-day-in var(--dur-day) ease-out both` delayed `calc(var(--row, 0) * var(--cascade-day))`.
  - `full`, phase `out`: `pop` → `berth-pop-out var(--dur-out) ease-in both`; `rise` (menu of the dock, preview) → `berth-sink-out var(--dur-out) ease-in both`.
  - `reduced`: phase `in` → `berth-fade-in var(--dur-fade) ease-out both`; phase `out` → `berth-fade-out var(--dur-fade) ease-in both`; no cascade, no card or day animation.
  - `full` and `reduced`, phase `before`: the card `opacity: 0` and no transform, no animation (it is measured in this phase).
  - phase `out`, every level: `pointer-events: none` on the card. `none`, phase `out`: `visibility: hidden`. `none`: no `animation` and no `transition` anywhere in this file.
  - Glass switch, from Task 1's decision: with **`GLASS_MOVES=no`**, `:root[data-surface="translucent"][data-motion="full"]` gives the menu and panel cards `berth-fade-in var(--dur-pop) ease-out both` in phase `in` and `berth-fade-out var(--dur-out) ease-in both` in phase `out` (preview cards keep their rise: they move inside the card, not against the window's edge); with **`GLASS_MOVES=yes`**, no such rule.
  - `.berth-accent-frame { box-sizing: border-box; border: var(--frame-stroke) solid var(--at-coral); background: color-mix(in oklab, var(--at-coral) var(--frame-fill), transparent); border-radius: var(--frame-radius); }` — the placement preview's look, for lots D and E.
- Volume gauge (spec lot A §4): in `slider.css`, `@property --v { syntax: "<number>"; inherits: true; initial-value: 0; }` and `[data-motion="full"] .berth-cc-slider:not([data-held="true"]) { transition: --v var(--dur-pop) ease-out; }`. Task 10 sets `data-held`. The rule is on the shared `ThickSlider`, so the brightness gauge eases too.

- [ ] **Step 1: Failing tests** in `motion.css.test.ts`: add `motion.css` and `slider.css` to the `test.each` (no `prefers-reduced-motion`, contains `[data-motion="full"]`); `the entrance and exit keyframes are the spec's` (regex on each keyframe body above); `phase in under full pops in 200 ms on ease-pop` (`/\[data-motion="full"\][^{]*\[data-popup-phase="in"\][^{]*\{[^}]*berth-pop-in var\(--dur-pop\) var\(--ease-pop\)/`); `exits run 120 ms ease-in` (same for `berth-pop-out var(--dur-out) ease-in` and `berth-sink-out`); `reduced only fades in 150 ms` (every rule whose selector holds `[data-motion="reduced"]` and an `animation` names only `berth-fade-in` or `berth-fade-out`, with `var(--dur-fade)`); `the cascades run only under full` (`--cascade-card` and `--cascade-day` appear only in rules whose selector holds `[data-motion="full"]`); `none hides a leaving card at once and animates nothing` (a `[data-motion="none"]` rule with `visibility: hidden`, and no `[data-motion="none"]` rule with `animation:` or `transition:` other than `none`); `the accent frame is 2 px of accent over 12 %` (the `.berth-accent-frame` body); `the volume gauge eases only under full and never while held` (`slider.css` matches `@property --v` and `/\[data-motion="full"\] \.berth-cc-slider:not\(\[data-held="true"\]\)\s*\{[^}]*transition: --v var\(--dur-pop\) ease-out/`); the glass switch test that matches Task 1's decision (present with `GLASS_MOVES=no`, absent with `yes`).
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/lib/motion.css.test.ts` — FAIL.
- [ ] **Step 3: Implement** `motion.css` (around 150 lines; a header comment cites the spec table and ADR 0004's decision) and the slider rule.
- [ ] **Step 4: Run** the same, `pnpm format:check`, `pnpm exec eslint .` — PASS.
- [ ] **Step 5: Commit** `feat: describe how popups enter and leave at each motion level`.

### Task 5: The motion level and the frame loop in the app

**Files:**
- Create: `apps/berth/src-tauri/src/motion.rs`, `apps/berth/src-tauri/src/frames.rs`, `apps/berth/src-tauri/src/frames/timeline.rs`
- Modify: `apps/berth/src-tauri/src/main.rs` (`mod frames; mod motion;`), `apps/berth/src-tauri/src/dock/slide.rs` (`animate(motion)` becomes `motion_level(motion, berth_shell::animations_enabled()) == MotionLevel::Full`; its test stays)

**Interfaces:**
- Produces `motion::level` and `frames::{animate, stop}` (above).
- `frames/timeline.rs` (pure, no Tauri): `pub(crate) struct Timeline<F> { .. }` with `insert(&mut self, key: &'static str, now: Instant, step: F)` (same key replaces, restarting its clock), `take_due(&mut self, now: Instant) -> Vec<(&'static str, f64, F)>` (every entry with its elapsed ms; the timeline is empty meanwhile, so a step may insert), `put_back(&mut self, key, start: Instant, step: F)` (ignored when the key was inserted again meanwhile), `remove(&mut self, key)`, `is_empty(&self) -> bool`.
- `frames.rs`: a thread-local `Timeline<Box<dyn FnMut(&AppHandle, f64) -> bool>>`; one `berth-frames` thread while it is not empty, waiting `berth_shell::wait_for_frame()` (16 ms sleep when it cannot), one step in flight at most, exactly as `dock/slide.rs::begin`. A step runs with no borrow of the timeline held (it may call windows, which deliver messages). The dock slide keeps its own ticker in this lot.

- [ ] **Step 1: Failing tests** in `timeline.rs`: `a_second_animation_under_the_same_key_replaces_the_first`; `elapsed_counts_from_each_start` (two keys started 10 ms apart report 30 and 20 ms at the same `now`); `a_step_that_ends_is_not_put_back_and_the_timeline_empties`; `a_key_inserted_during_its_step_wins_over_put_back`. In `motion.rs`, no test of its own (it reads the lock and Windows); `dock/slide.rs`'s `only_comme_windows_can_slide_and_it_follows_windows` must still pass.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth frames` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth` and clippy — PASS.
- [ ] **Step 5: Commit** `feat: run berth's window animations on one frame loop`.

### Task 6: The popup show and leave protocol (Rust)

Spec lot A §2.

**Files:**
- Create: `apps/berth/src-tauri/src/popup/motion.rs` (pure state)
- Modify: `apps/berth/src-tauri/src/popup.rs` (events, `shown`, `leave`, `out_done`, `leaving`, the deadline timer; keep it under 300 lines, the pure part lives in `popup/motion.rs`)
- Modify: `apps/berth/src-tauri/src/commands/menu.rs` (`popup_out_done`, synchronous like `popup_glass`, so it runs on the main thread), `main.rs`, `build.rs`, `capabilities/default.json`, `capabilities/panel.json`, `capabilities/preview.json` (`allow-popup-out-done`, wherever `allow-popup-glass` is), `apps/berth/src/lib/ipc.ts` (`popupOutDone: (token: number) => invoke<void>("popup_out_done", { token })`)
- Modify: `docs/adr/0004-translucent-surfaces.md` (same section as Task 1: « Leaving popups » — the view plays its exit, Rust hides at the latest after 160 ms, at once under none)

**Interfaces:**
- `popup/motion.rs`:
  ```rust
  pub enum Leave { HideNow, Animate(u32) }            // Debug, PartialEq, Eq
  #[derive(Default)] pub struct PopupMotion { .. }     // per label: shown, leaving token, last key; next token
  impl PopupMotion {
      pub fn show(&mut self, label: &str, key: Option<u32>) -> bool; // cancels a leave; true = tell the view (it was hidden or leaving, key is None, or key changed)
      pub fn leave(&mut self, label: &str, level: MotionLevel) -> Option<Leave>; // None while it already leaves; HideNow under None level or when not shown
      pub fn finish(&mut self, label: &str, token: u32) -> bool;   // the view's done or the deadline: true = hide now (token current)
      pub fn hidden(&mut self, label: &str);                       // after the hide
      pub fn leaving(&self, label: &str) -> bool;
  }
  ```
- `popup.rs`: `shown` calls `PopupMotion::show` and, when it says so, emits `POPUP_SHOWN_EVENT` with `PopupShown` from `fn anchor_in(anchor: (i32, i32), window: (i32, i32, i32, i32)) -> (i32, i32)` (anchor minus the window's origin, clamped to `0..=w`, `0..=h`). `leave` reads `crate::motion::level(app)` (never with the core lock held), then: `HideNow` → hide with `berth_shell::hide(handle)`, `hidden`; `Animate(token)` → emit `POPUP_OUT_EVENT` with `token`, spawn `tokio::time::sleep(OUT_DEADLINE_MS)` then `later(main) → finish(label, token)`; `out_done` and the deadline both go through `finish`, which hides only for the current token.

- [ ] **Step 1: Failing tests** in `popup/motion.rs`: `none_hides_at_once` (`leave(.., MotionLevel::None)` = `Some(HideNow)`); `a_hidden_popup_hides_at_once` (never shown → `HideNow`); `full_waits_for_the_view_then_hides` (`Animate(t)`, `finish(t)` true, then `finish(t)` false); `reduced_waits_too`; `leaving_twice_keeps_the_first_token` (second `leave` = `None`, `finish(first)` true); `a_show_during_a_leave_cancels_it` (`leave` → `Animate(t)`, `show(.., Some(2))` true, `finish(t)` false, `leaving` false) (Review Focus 1); `a_late_done_hides_nothing` (`Animate(t1)`, show, `leave` → `Animate(t2)`, `finish(t1)` false, `finish(t2)` true); `show_tells_the_view_only_when_needed` (first show true; same key while shown false; other key true; `None` key always true; after `hidden`, same key true). In `popup.rs`: `the_anchor_is_inside_the_window` (`anchor_in((150, 40), (100, 30, 200, 100)) == (50, 10)`; left of it → x 0; below → y 100). `commands/allow_list.rs` covers the command.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth popup` — FAIL.
- [ ] **Step 3: Implement**; the state is a thread-local, main thread only, like `POPUPS`. ADR paragraph.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth` (allow_list included), clippy, `pnpm -r exec tsc --noEmit` — PASS.
- [ ] **Step 5: Commit** `feat: let a popup play its exit before rust hides it`.

### Task 7: Menu, panel and preview windows use the protocol

**Files:**
- Modify: `apps/berth/src-tauri/src/menu.rs` (`show` → after `window.show()`, `popup::shown(app, LABEL, None, cursor, rect)`; the three hides — focus lost in `create`, `close`, `foreground_changed` — become `popup::leave(app, LABEL)`; `dock::menu_open(app, false)` stays immediate)
- Modify: `apps/berth/src-tauri/src/panel.rs` (`show` → `popup::shown(app, LABEL, Some(open.count), anchor, rect)` where the anchor is `place::origin_anchor`; `close` and `fold` → `popup::leave` instead of `window.hide()`; `closed(app, count)` and `tell_core` stay immediate; `fn shown(window)` becomes `window.is_visible() && !popup::leaving(LABEL)`, so a leaving panel neither toggles, nor dismisses again, nor reclaims the foreground)
- Modify: `apps/berth/src-tauri/src/panel/opening.rs` (`Open` gains `pub pointer: Option<(i32, i32)>`, given by `Panels::open`; tests updated for the new argument only), `apps/berth/src-tauri/src/panel/place.rs` (`pub fn origin_anchor(pointer: Option<(i32, i32)>, strip: (i32, i32, i32, i32), card_x: i32) -> (i32, i32)`: x = the pointer's x when the pointer lies inside `strip`, else `card_x`; y = the strip's bottom edge)
- Modify: `apps/berth/src-tauri/src/preview/opening.rs` (`ready`: when it opens or the opening changed, `popup::shown(app, LABEL, Some(opening), (target.center_x, at.window.y + at.window.h), (x, y, w, h))`; the pictures are shown after `picture_delay`; `close` → `popup::leave` instead of `berth_shell::hide`, the pictures are dropped at once as today)
- Create: `apps/berth/src-tauri/src/preview/motion.rs` (`pub fn picture_delay(index: usize, level: MotionLevel) -> u32`: `Full` → `DUR_RISE_MS + cascade_delay_ms(index, CASCADE_CARD_MS, Full)`; `Reduced` → `DUR_FADE_MS`; `None` → 0)
- Modify: `docs/adr/0016-dock-window-previews.md` (a short « Motion (2026-12-16) » note: the live pictures land after their card, since DWM draws them outside the view's transforms)

**Interfaces:** Consumes Task 6; `panel::open` passes `berth_shell::cursor_position()` as `pointer`. A delayed picture is shown only if the opening is still current when its timer fires (compare `p.opening`), through `preview::later`.

- [ ] **Step 1: Failing tests.** `panel/place.rs`: `a_click_anchors_the_panel_at_the_pointer` (pointer inside the strip → its x, strip bottom); `a_keyboard_opening_anchors_it_at_the_card` (pointer outside → `card_x`). `preview/motion.rs`: `pictures_land_with_their_card` (`Full`: 260, 310, 360 for 0, 1, 2; `Reduced`: 150; `None`: 0). Existing `panel/opening.rs` tests updated and passing.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth panel preview` — FAIL.
- [ ] **Step 3: Implement.** Review every `hide()` of the three labels: `rg -n "hide\(" apps/berth/src-tauri/src/menu.rs apps/berth/src-tauri/src/panel.rs apps/berth/src-tauri/src/preview` returns nothing afterwards (every hide of these windows goes through `popup::leave`). `preview::destroy` still destroys at once (closing the docks).
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth`, clippy — PASS.
- [ ] **Step 5: Commit** `feat: open menus, panels and previews from their anchor and let them leave`.

### Task 8: The popup motion hook (views)

**Files:**
- Create: `apps/berth/src/lib/popupMotion.ts`, `apps/berth/src/lib/popupMotion.test.tsx`

**Interfaces:**
```ts
export const POPUP_SHOWN_EVENT = "berth://popup-shown";
export const POPUP_OUT_EVENT = "berth://popup-out";
export type PopupPhase = "before" | "in" | "out";
export type PopupFrom = "pop" | "rise";
export interface PopupShown { x: number; y: number }   // physical px from the window's top-left
/** The anchor in CSS px from the card's top-left, clamped to the card. */
export function cardOrigin(shown: PopupShown, dpr: number, card: { left: number; top: number; width: number; height: number }): { x: number; y: number };
/** The exits whose end the hook reports. */
export const OUT_ANIMATIONS: ReadonlySet<string>; // berth-pop-out, berth-sink-out, berth-fade-out
/** Fallback end of an exit whose animationend never comes. */
export const OUT_FALLBACK_MS = 200;
export function usePopupMotion(from: PopupFrom, card: RefObject<HTMLElement | null>): {
  phase: PopupPhase;
  listening: boolean;            // both listeners stand: the window may ask to be shown
  leave: () => void;             // the view closes the popup itself
  reset: () => void;             // a new opening is about to be measured
  frameProps: { "data-popup-phase": PopupPhase; "data-popup-from": PopupFrom; "aria-hidden"?: true; inert?: true;
                style: CSSProperties; onAnimationEnd: (event: AnimationEvent) => void };
};
```
Behaviour: starts in `before`. `POPUP_SHOWN_EVENT` → `in`, and `--popup-ox` / `--popup-oy` (px) from `cardOrigin(payload, devicePixelRatio, card's offsetLeft/offsetTop/offsetWidth/offsetHeight)`. `POPUP_OUT_EVENT` → `out`, keeps the token. `leave()` → `out`, except when `document.documentElement.dataset.motion === "none"` → `before` at once. `reset()` → `before`. In `out`: `aria-hidden` and `inert` on the frame; an `animationend` whose `animationName` is in `OUT_ANIMATIONS`, or `OUT_FALLBACK_MS` elapsed, ends it: phase `before`, and `intents.popupOutDone(token)` once the token is known (sent when it arrives if the end came first; never twice for one token).

- [ ] **Step 1: Failing tests** (jsdom, mocked `@tauri-apps/api/event` and `invoke` like `PanelWindow.test.tsx`): `cardOrigin turns the anchor into card px` (`{x: 150, y: 30}`, dpr 1.5, card at left 8 → `{x: 92, y: 20}`; clamped to `[0, width]`); `the phase starts before and goes in when Rust says the window is shown` (and the origin variables are set); `Rust's leave plays the exit, and its end sends the token once` (dispatch an `animationend` with `animationName: "berth-pop-out"` → `popup_out_done` `{token: 7}`, a second end sends nothing); `an exit ended before its token sends it when the token comes` (`leave()`, `animationend`, then the out event → one send); `an unrelated animation end does not end the exit` (`berth-day-in`); `a leaving popup is hidden from assistive technology` (`aria-hidden="true"`, `inert`); `under none leave goes straight to before`; `listening is true once both listeners stand`; `the fallback ends an exit without animationend` (fake timers, 200 ms).
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/lib/popupMotion.test.tsx` — FAIL.
- [ ] **Step 3: Implement** (around 120 lines).
- [ ] **Step 4: Run** the same, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm exec typedoc` — PASS.
- [ ] **Step 5: Commit** `feat: give popup views one way to enter and leave`.

### Task 9: Menu, panel and preview views wear the motion

Spec lot A §1–3. R2 and R3 changed `menu.css`, `bar.css` and `berth.css` materials; this task changes none of those files.

**Files:**
- Modify: `apps/berth/src/views/menu/MenuWindow.tsx` (`usePopupMotion(from, frame-child ref)`; `from` = `"pop"` for `tile`, `"rise"` for `dockApp` and `dockBackground`; `frameProps` spread on the frame `div`; `reset()` when a new opening arrives; `show_menu` waits for `listening` too)
- Modify: `apps/berth/src/views/panel/PanelWindow.tsx` (`usePopupMotion("pop", card ref)`; `reset()` on each new opening; the view's own close (`dismiss`, `page`, `chosen`) calls `leave()` instead of taking the panel off; the panel is drawn while `closed !== count || phase === "out"`; the `ResizeObserver` measures with `entry.borderBoxSize[0]` (`inlineSize`, `blockSize`, ceiled), which ignores transforms)
- Modify: `apps/berth/src/views/preview/PreviewWindow.tsx` (wrap `.berth-preview` in a `div` carrying `frameProps` with `usePopupMotion("rise", panel ref)`; `reset()` when a content of a new opening arrives, before the layout effect measures; `preview_ready` waits for `listening`; each `.berth-preview-card` gets `style={{ "--i": index }}`)
- Modify tests: `MenuWindow.test.tsx`, `PanelWindow.test.tsx`, `PanelWindow.keyboard.test.tsx`, `PreviewWindow.test.tsx` (their event mocks also serve `berth://popup-shown` and `berth://popup-out`)

- [ ] **Step 1: Failing tests.** MenuWindow: `a tile menu pops and a dock menu rises` (`data-popup-from`); `the card is measured in the before phase and enters when shown` (phase `before` at `show_menu`, `in` after the shown event); `a new target is measured again before it enters`. PanelWindow: `Escape plays the exit: the menu leaves the accessibility tree at once and the card stays until its exit ends` (`queryByRole("menu")` null, `.berth-panel` present, `animationend` `berth-pop-out` → `.berth-panel` gone); `under none Escape takes the panel off at once` (root `data-motion="none"`) (Review Focus 2); `a panel Rust closed during its exit stays until the exit ends`; keep `a panel Rust closed is taken off the view…` as it is (no out event: off at once); `a later size is measured without the entrance's transform` (a `ResizeObserver` stub reporting `borderBoxSize`). PreviewWindow: `cards rise one after the other` (`--i` 0, 1, 2); `a new opening is measured before it enters` (phase `before` when `preview_ready` is sent) (Review Focus 3). Existing tests keep passing, adapted only for the waiting on `listening`.
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/menu src/views/panel src/views/preview src/views/bar` — FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `pnpm -r test`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm format:check` — PASS.
- [ ] **Step 5: Commit** `feat: open menus, panels and previews from where they were called`.

### Task 10: The clock's days and the volume gauge

Spec lot A §3 (days) and §4 (gauge). R2 touched `clock.css` and `control.css`; this task edits neither (the rules are in `motion.css` and `slider.css`, Task 4).

**Files:**
- Modify: `apps/berth/src/views/bar/clock/ClockPanel.tsx` (each `.berth-clock-day` gets `style={{ "--row": rowIndex }}`, its week's index 0–5 in `monthWeeks`), `apps/berth/src/views/bar/control/ThickSlider.tsx` (`data-held={held}` on `.berth-cc-slider`)
- Modify tests: `apps/berth/src/views/bar/clock/ClockPanel.test.tsx`, `apps/berth/src/views/bar/control/ThickSlider.test.tsx`

- [ ] **Step 1: Failing tests.** `the days carry their row for the cascade` (42 days, the first seven `--row: 0`, the last seven `--row: 5`); `a held slider says so, so the gauge follows the pointer without delay` (`data-held="true"` after `pointerDown`, `"false"` after `pointerUp`).
- [ ] **Step 2: Run** `pnpm --filter @berth/app exec vitest run src/views/bar/clock src/views/bar/control` — FAIL.
- [ ] **Step 3: Implement.** A month change mounts new day cells, which cascade again while the panel's phase is `in`: accepted (the action is immediate, the cascade only dresses it).
- [ ] **Step 4: Run** `pnpm -r test` and the Linux gate — PASS.
- [ ] **Step 5: Commit** `feat: cascade the clock's days and ease the volume gauge`.

### Task 11: The accent frame window in berth-shell

Spec lot A §5. Per-pixel alpha with `UpdateLayeredWindow` on a premultiplied ARGB bitmap; no glass.

**Files:**
- Create: `crates/berth-shell/src/layered.rs` (the click-through layered window both layers share: `pub(crate) struct Layered`, `open(class: PCWSTR, title: &str)`, `handle()`, `show_below(rect, pixels: &[u32], opacity: u8, above) -> io::Result<()>` — the body of today's `ZoneLayer::show_below`, with `SourceConstantAlpha: opacity`; the window procedure and `ex_styles()` move here)
- Modify: `crates/berth-shell/src/zone_layer.rs` (a thin wrapper on `Layered`, opacity 255; public API, title and tests unchanged)
- Create: `crates/berth-shell/src/accent_frame.rs` (`AccentFrame`, `TITLE`, `FrameStyle`; keeps the last painted size and style with its pixels, so a fade repaints nothing), `crates/berth-shell/src/accent_frame/paint.rs` (`paint_frame`)
- Modify: `crates/berth-shell/src/lib.rs` (`mod accent_frame; mod layered;`, `pub use accent_frame::{paint_frame, AccentFrame, FrameStyle, TITLE as ACCENT_FRAME_TITLE};`), `crates/berth-shell/README.md`

**Interfaces:** Produces the berth-shell items above. `paint_frame`: every pixel outside the rounded rectangle of radius `radius_px` is 0; inside, the fill is the accent at `fill_alpha`, and the band of `stroke_px` along the rounded edge is the accent at 255; the rounded edge is antialiased on one pixel (coverage by distance to the arc), colours premultiplied (`c · a / 255`, rounded), BGRA in a `u32` as `0xAARRGGBB`. Interior rows are copied from one computed row.

- [ ] **Step 1: Failing tests.** `paint.rs`: `at_scale_follows_the_screen` (`FrameStyle::at_scale([0xd6, 0x54, 0x3d], 1.5)` → stroke 3, radius 21, fill_alpha 31; at 1.0 → 2, 14, 31); `the_corner_outside_the_radius_is_clear` (pixel (0, 0) of a 100 × 60 frame = 0); `the_stroke_is_the_accent_at_full_strength` (pixel (50, 0) = `0xFFD6543D`); `the_fill_is_the_accent_at_12_percent_premultiplied` (pixel (50, 30) = alpha 31, red `round(0xD6 · 31 / 255)` = 26 → `0x1F1A0A07`); `a_frame_has_width_times_height_pixels`. `accent_frame.rs`: `the_frame_is_click_through_without_focus_or_region` (as `layer_is_click_through_and_has_no_region`: `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, `GetWindowRgn` = `RGN_ERROR`) (Review Focus 4); `the_frame_is_titled_for_the_bench` (« Berth placement »); `show_below_accepts_an_opacity` (opacity 0, 128, 255 all `Ok`). `zone_layer.rs` tests unchanged and passing.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth-shell accent_frame zone_layer` — FAIL.
- [ ] **Step 3: Implement**; `//!` of `accent_frame.rs` cites `UpdateLayeredWindow` and `CreateDIBSection` on Learn and says it wears no glass and never takes a region.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test -p berth-shell`, clippy — PASS.
- [ ] **Step 5: Commit** `feat: paint an accent frame on a layered window`.

### Task 12: The placement preview becomes the accent frame

Spec lot A §5: replaces `plate_dress` / `Plate::set_fill`.

**Files:**
- Create: `apps/berth/src-tauri/src/placement/ghost.rs` (pure: `pub struct GhostFrame { pub rect: Rect, pub opacity: u8 }`, `pub fn ghost_frame(level: MotionLevel, target: Rect, elapsed_ms: f64) -> (GhostFrame, bool)` — the frame and whether more frames follow)
- Rewrite: `apps/berth/src-tauri/src/placement/preview.rs` (an `AccentFrame` instead of a `Plate`: `pub fn show(app: &AppHandle, at: Option<Ghost>, above: WindowHandle)` with `pub struct Ghost { pub rect: Rect, pub dpi_scale: f64 }`; a new rect, or coming into view, restarts the appearance at the new place through `frames::animate(app, "placement-ghost", …)`; the same rect only moves it under `above` (Ctrl pressed or released: it stays just under the zone layer, as today); hiding is instant and stops the animation; the style is `FrameStyle::at_scale(accent, dpi_scale)`, read each time it comes into view)
- Modify: `apps/berth/src-tauri/src/placement/drag.rs` (pass `Ghost { rect, dpi_scale: m.dpi_scale }` where `at` is built, line ~225)
- Modify: `apps/berth/src-tauri/src/surface.rs` (`pub fn accent_rgb(dark: bool) -> [u8; 3]` from the recorded `ACCENT` value, through a pure `fn accent_of(param: &str, dark: bool) -> Option<[u8; 3]>`; Corail `#d6543d` light / `#f27a63` dark when nothing is recorded yet)
- Modify: `crates/berth-shell/src/plate.rs` and `crates/berth-shell/src/plate/fill.rs` → rename to `plate/blur.rs` holding `blur_behind` only (remove `Plate::set_fill`, `Plate::fill`, `FILLS`, `erase`, `forget`, `colorref`, the `WM_ERASEBKGND` arm and the two fill tests; the dock's plate keeps working as before)
- Modify: `docs/adr/0011-window-placement.md` (section « Preview as an accent frame (2026-12-16) »: what it looks like, why no glass, the 160 ms appearance per level, the title « Berth placement » for the bench; the line « The preview's theme is read when the plate opens » is replaced: theme and accent are read at each appearance), `crates/berth-shell/README.md` (`Plate` no longer paints solid)

**Interfaces:** Consumes `AccentFrame`, `FrameStyle` (Task 11), `frames::animate`, `motion::level` (Task 5), `EASE_OUT`, `DUR_GHOST_MS`, `DUR_FADE_MS`, `scale_about_center` (Task 2). `ghost_frame`: `Full` → `k = EASE_OUT.ease(min(elapsed / 160, 1))`, opacity `round(255 · k)`, rect `scale_about_center(target, 0.94 + 0.06 · k)`, more while `elapsed < 160`; `Reduced` → rect `target`, opacity `round(255 · EASE_OUT.ease(min(elapsed / 150, 1)))`, more while `elapsed < 150`; `None` → `(target, 255)`, no more. The theme is `surface::theme(...)`'s (`!= Some("light")` is dark, as today).

- [ ] **Step 1: Failing tests.** `ghost.rs`: `full_starts_small_and_clear` (target (100, 100, 1000, 500), 0 ms → rect (130, 115, 940, 470), opacity 0, more); `full_lands_on_the_place_at_160_ms` (rect = target, 255, no more); `full_grows_and_brightens_monotonically` (sampled every 16 ms); `reduced_only_fades_in_150_ms` (rect always the target; opacity 0 at 0, 255 at 150, no more); `none_is_there_at_once`. `surface.rs`: `the_frame_is_the_accent_of_the_worn_theme` (`accent_of("d6543d,ffffff,c4442e,f27a63,250e0a,e06a54", false) == Some([0xd6, 0x54, 0x3d])`, `true` → `[0xf2, 0x7a, 0x63]`, `""` → `None`) (Review Focus 4). The old `plate_dress` tests are deleted with their code.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth placement surface` — FAIL.
- [ ] **Step 3: Implement.** `rg -n "set_fill|plate_dress|plate_accent|PlateDress" crates apps` returns nothing afterwards.
- [ ] **Step 4: Run** `tools/win/berth-win cargo test --workspace`, clippy, `cargo doc` through berth-win — PASS.
- [ ] **Step 5: Commit** `feat: show the place of a dragged window as an accent frame`.

### Task 13: Lot A bench and acceptance (controller)

**Files:**
- Create: `docs/recette/motion-lot-a.md`

- [ ] **Step 1:** Full gate green: `tools/check.sh` (or each command of the Global Constraints, with counts).
- [ ] **Step 2:** Debug build on the bench, the owner warned, `bt idle 120` before each action. For Animations = Comme Windows (full), Réduites, Aucune, at Transparence 0 and 100: open and close the Berth menu, an application menu, « Fenêtre », the tray list, the control center (move the volume by click and by drag), the clock panel (open, change month), a tile's menu, a dock app's menu, the dock background's menu, the dock previews; for each, « entre depuis son ancre », « sort en un mouvement », « fondu seul » or « instantané » as the spec's table asks; a fast second opening during an exit (Review Focus 1); Escape and a click outside.
- [ ] **Step 3:** Placement: drag a window to the left edge, a corner, the top, with Ctrl (the zones over the frame), at Transparence 0, 50, 100, both themes, accent Corail then Bleu; on the 150 % portrait screen (radius and stroke scaled); each level. Note any stutter of the frame at 4K under full (it is repainted at each frame of its 160 ms). Measure the frame timing on a 4K half zone under full (it reallocates and repaints at each frame of the .94→1 scale); fallback if it stutters: fade only, no scale, above an area threshold.
- [ ] **Step 4:** Record « respecte / ne respecte pas / sans objet » per case in `docs/recette/motion-lot-a.md`; ask the owner to look at the previews' pictures landing after their cards.
- [ ] **Step 5: Commit** `docs: record the motion lot A bench`.

---

## Self-review against the spec

**Coverage.**

| Spec | Task |
|---|---|
| Niveaux de mouvement: menus/panels full = movement + fade, reduced = 150 ms fade, none = instant | 4 (rules), 8 (none → no wait), 6 (Rust hides at once under none) |
| Rust-moved Berth windows (the plate): interpolation / direct jump | 12 (`ghost_frame`: full scales, reduced fades in place, none instant) |
| Cascades only under full | 4 (`--cascade-*` only under `[data-motion="full"]`), 7 (`picture_delay` uses `cascade_delay_ms`) |
| Durées et courbes in `tokens.css`, Rust mirror | 2, 3 (fixture-pinned) |
| §1 every listed popup enters from its anchor, `translateY(-8px) scale(.95)` 200 ms ease-pop; dock ones `translateY(12px) scale(.96)` | 4, 7 (anchors), 9 (menu window: tile, dock app, dock background; panel window: Berth menu, application menus, Fenêtre, Aide, tray list, control center, clock; preview window) |
| §2 exit 120 ms ease-in `translateY(-4px) scale(.97)` + fade, view signals the end, Rust hides ≤ 160 ms, none at once | 4, 6, 7, 8 |
| §3 days row by row 12 ms / 220 ms; preview cards +50 ms; full only | 4, 9, 10 |
| §4 volume gauge 200 ms ease-out, none while dragging | 4, 10 |
| §5 placement frame: 2 px accent, 12 % fill, radius 14 scaled, no glass, `UpdateLayeredWindow`, 160 ms fade + scale .94 under full, fade under reduced, none instant, reappears at a new zone, under the zone layer with Ctrl, follows theme and accent, replaces `plate_dress` / `Plate::set_fill` | 11, 12 |
| §6 glass measurement first, fade only above 0 if it shows, ADR 0004 | 1, 4 (switch) |
| À éviter: no focus-taking popup, no animation delaying an action, no unbounded wait, no `SetWindowRgn`, no movement under reduced/none | Global Constraints; 6 (deadline), 7 (state changes stay immediate), 11 (no region test), 4 (reduced/none tests) |

**Type consistency.** `MotionLevel` is berth-core's everywhere (Tasks 2, 5, 6, 7, 12). Durations are `u32` ms in Rust and `ms` tokens in CSS, both from `tokens()` through the fixture. `PopupShown { x, y }` (Rust, camelCase on the wire: `x`, `y`) matches the TS `PopupShown`. The out token is `u32` in Rust and `number` in TS, sent as `{ token }`. The popup card selectors (`.berth-menu`, `.berth-panel`, `.berth-preview`) are the existing roots (`ContextMenu.tsx:91`, `DockMenu.tsx:75`, `Popup.tsx:124`, `ClockPanel.tsx:91`, `ControlCenter.tsx:77`, `PreviewWindow.tsx`). Rects: `berth_core::layout::Rect` in the core and the ghost, `(i32, i32, i32, i32)` tuples at the window API as today.

**Choices made here, for the owner's review.**

- The dock previews enter in `--dur-rise` (260 ms) with +50 ms per card, as the token table and the mockup say, rather than lot A §1's general 200 ms. The preview's container only fades; its cards rise.
- What rose from the dock (a dock menu, the previews) leaves toward the dock, `translateY(4px) scale(.97)`, the mirror of §2's `-4px`.
- The live window pictures of the previews appear once their card has landed (260 ms + 50 ms per card under full, 150 ms under reduced): DWM draws them outside the view and cannot follow a CSS transform.
- The gauge easing applies to the shared `ThickSlider`, so the brightness gauge eases too.
- A month change in the clock panel replays the days' cascade.
