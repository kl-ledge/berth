# Widget Surfaces, Lot 1 (Free Sizes) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement your tasks. Steps use checkbox (`- [ ]`) syntax for tracking. The coordinator (Pim) gives each task through `ledge task`; do only the tasks given to you.

**Goal:** A tile takes any size in whole grid cells its widget allows, chosen with a handle on its corner, the pill or the right-click menu.

**Architecture:** In `berth-core`, a size becomes a pair (columns, rows) and each widget kind has an `Allowed` set; the core alone decides what a tile may take and publishes it per tile. The views draw what the snapshot says. The handle is a small window of its own, built like the size pill, and Rust follows the mouse during the gesture.

**Tech Stack:** Rust, Tauri 2, WebView2, React, Vitest. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-31-widget-surfaces-design.md`, § 1 and the last line of § 4. Mockup, the reference for look and copy: `docs/mockups/berth-widget-page.html`, « Bureau » screen.

## Global Constraints

- Sizes are columns then rows, 1 to 8 each. `min` and `max` bound columns and rows separately.
- `small`, `wide`, `large` stay accepted everywhere they are read and mean `1x1`, `2x1`, `2x2`. A widget written for v0.28 works unchanged.
- Berth's own widgets keep their declared sizes and their components keep `"small" | "wide" | "large"`.
- Tiles already placed do not move and do not change size when Berth updates.
- The pill and the menu keep today's rule: a tile without room at its cell goes to the nearest free one. The handle never moves the tile.
- Not in this lot: `bar`, per-widget settings pages, new setting types, programs. No release, push or merge.
- `berth-core`: no Windows, no Tauri. `unsafe` and Win32 only in `berth-shell`. A command validates, calls, returns. No `SetWindowRgn`.
- French on screen, English in code. Commits: Conventional Commits, no scope, ending with the `Co-Authored-By` line your session gives you.
- Work on local branches only. No company name, host or e-mail in any file or commit.

## Review Focus

- A widget's update removes the size a placed tile has: the tile stays, shown at the largest allowed size that fits inside its old one, and the old size returns if the widget allows it again (task 2).
- A tile stored larger than its screen, shown reduced, then duplicated or resized: the copy takes the shown size, and the choice replaces the stored one (task 2).
- The pointer goes left of or above the tile, or to another screen, during the gesture: the size stops at 1 and at the edge of the tile's own grid (task 3).
- The layout is locked, or the tile removed, during the gesture: nothing changes, and the frame and the handle go (tasks 3, 6).
- Widget scale 75 or 150 % on a 125 % screen: the frame lands exactly on the cells (task 3).

## Who does what, and in which order

| Task | Owner | Needs |
|---|---|---|
| 1, 2, 3, 6 | Dev-Rust | in that order |
| 4, 5, 7 | Dev-Vues | 4 needs 2 merged; it can be prepared from the interfaces below |
| 8 | Dev-Vues | everything |

The integration branch is `feat/widget-sizes`. The snapshot fixture changes in task 2, so Vitest is red on that branch until task 4 lands.

---

### Task 1: A size is a number of cells

**Files:**
- Modify: `crates/berth-core/src/layout/grid.rs`, `crates/berth-core/src/lib.rs` (`SETTINGS_VERSION` 23), `crates/berth-core/src/settings/migrate.rs`, and every use of `Size::{Small,Wide,Large}` in the workspace

**Interfaces:**
- Produces: `struct Size { cols: u16, rows: u16 }` (private fields, `Copy + Eq + Hash`), `Size::new(cols: u16, rows: u16) -> Option<Size>` (`None` outside `1..=Size::MAX`), `Size::MAX: u16 = 8`, `Size::{SMALL, WIDE, LARGE}`, `cells(self) -> (u16, u16)`, `area(self) -> u16`, `within(self, other: Size) -> bool` (both dimensions at most the other's), `Display` and `Serialize` as `"2x1"`, `FromStr` and `Deserialize` from `"2x1"` or an old name.

- [ ] **Step 1: Write the failing tests** in `grid.rs`:
  - `to_string(&Size::WIDE)` is `"\"2x1\""`; `"small"`, `"wide"`, `"large"`, `"1x4"`, `"8x8"` read back as the right cells;
  - `"0x1"`, `"9x1"`, `"2×1"`, `"2x"`, `"02x1"`, `" 2x1"`, `"2x1x1"`, `"medium"` are errors;
  - on `trial()`, `tile_rect` of a 1×4 and a 4×2 tile spans the first cell's left/top to the last cell's right/bottom, within 1 px, at 75, 100 and 150 %.

  And in `migrate.rs`: a v22 document with `"small"`, `"wide"` and `"large"` tiles gives version 23, the same ids, monitors and cells, and sizes 1×1, 2×1, 2×2; saved, it contains `"2x1"` and no `"wide"`.
- [ ] **Step 2: Run** `cargo test -p berth-core`. Expected: FAIL to compile.
- [ ] **Step 3: Implement.** Reading accepts the old names, so 22 → 23 needs no rewriting step: add its line to the list in `migrate`'s doc (« 22 → 23: tile sizes in cells »); the version changes so that an older Berth leaves the file alone. Update `AGENTS.md`'s « currently 22 ».
- [ ] **Step 4: Run** `cargo test -p berth-core`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `cargo fmt --all -- --check`. Expected: PASS, except the snapshot fixture, blessed in task 2.
- [ ] **Step 5: Commit** `feat: store tile sizes in grid cells`.

### Task 2: What each widget allows

**Files:**
- Create: `crates/berth-core/src/layout/allowed.rs`, `crates/berth-core/tests/built_in_sizes_fixture.rs`, `crates/berth-core/tests/fixtures/built-in-sizes.json`
- Modify: `external/manifest.rs`, `external/mod.rs`, `layout/resolve.rs`, `core/{mod,external,frames,intents}.rs`, `snapshot.rs`, `tests/fixtures/snapshot.json`

**Interfaces:**
- Consumes: task 1.
- Produces:
  - `enum Allowed { List(Vec<Size>), Range { min: Size, max: Size } }` with `contains(Size) -> bool`, `smallest() -> Size` (least area, then fewest rows), `is_single() -> bool`, `offered() -> Vec<Size>`, `shown_as(&self, stored: Size, grid: (u16, u16)) -> Option<Size>`
  - `external::built_in_sizes(kind: &str) -> Option<Allowed>`; `Manifest.sizes: Allowed`
  - `Core::allowed(&self, kind: &WidgetKind) -> Option<Allowed>` (`None`: not installed or in error)
  - `Placed.size: Size`, the size shown. `resolve` takes `allowed: &dyn Fn(&WidgetKind) -> Option<Allowed>` as its last parameter
  - `TileView { id, kind, size, sizes, can_grow, resizable }`: `size` is the size shown, `sizes` what the pill and menu offer, `can_grow` those of `sizes` with room, `resizable: bool` whether the handle shows. When `allowed` is `None` (not installed or in error): `sizes` and `can_grow` are `[size]`, `resizable` is `false`, as the menu shows today. `ExternalView.sizes` is `offered()`.

- [ ] **Step 1: Write the failing tests.**
  - `offered()`: a list by area then rows, the six smallest when longer; a range gives those it contains of 1×1, 2×1, 2×2, 1×4, 2×4, 4×2, in that order; a range containing none of them (3×3 to 5×5) gives its `min` and `max`, once when they are equal.
  - `shown_as`: the stored size when allowed and no larger than the grid; else the allowed size of largest area (then most columns) within both the stored size and the grid; else `smallest()` if the grid holds it; else `None`. Examples: range 1×1–8×8, stored 4×4, grid 6×3 → 4×3; list 1×1, 2×2, stored 2×4 → 2×2; list 2×2, stored 1×1, grid 6×4 → 2×2; list 2×2, grid 1×4 → `None`.
  - manifest, with `"format": 2`: `["1x1","2x1","2x2","1x4"]` and `{ "min": "1x1", "max": "4x4" }` parse. The same without `format`, or with 1: `widget.json : ces tailles demandent « "format": 2 ».` `["small","1x1"]`, `[]`, `["9x1"]`, `min` larger than `max` in one dimension, a missing `min`: `widget.json : « sizes » n'est pas valide.` `["small","wide"]` parses with no `format`, 1 or 2. `"format": 3`: today's newer-version line.
  - `resolve`: tiles that fit where they are keep their cell; a 4×4 tile on a 6×3 grid is shown 4×3 at its cell and stored 4×4, and comes back to 4×4 on a larger grid; a tile whose size grew past its stored one (`smallest()` case) only takes a free place and never displaces a tile that fits. An unknown kind keeps its stored size, or is not shown when the grid is smaller.
  - core: `resize` to a size not allowed is `Refusal::BadValue`; adding takes `smallest()`; duplicating a reduced tile copies the shown size; resizing it stores the choice; dropping it uses `shown_as` for the target screen's grid and keeps the stored size, on the same screen and to a larger one; a widget whose manifest drops then gives back a size behaves as in Review Focus; `tile_frame` uses the shown size.
  - `built_in_sizes`: the fixture (`{ "<kind>": ["1x1", …] }`, written with `BERTH_BLESS=1` like `sky-labels.json`) equals the function for every one of `BUILT_IN_KINDS`: 1×1, 2×1, 2×2 for all, except `system` and `network`: 1×1, 2×1.
- [ ] **Step 2: Run** `cargo test -p berth-core`. Expected: FAIL to compile.
- [ ] **Step 3: Implement.** `resolve` gets one more pass: first the tiles shown at their stored size at their cell, then the reduced ones at their cell, then today's last two. Stored cells may overlap, since a tile can be put on those of a tile not shown: a reduced tile must never take the place of an exact one (`resolve.rs`'s existing 2×1 grid test stays as it is).
- [ ] **Step 4: Bless the snapshot fixture** with `BERTH_BLESS=1 cargo test -p berth-core --test snapshot_fixture`; read the diff: only sizes and the new tile fields. Then the three commands of task 1, step 4. Expected: PASS.
- [ ] **Step 5: Commit** `feat: let a widget allow sizes in grid cells`.

### Task 3: The gesture's rules

**Files:**
- Create: `crates/berth-core/src/core/resize.rs`, with its tests

**Interfaces:**
- Consumes: `Core::allowed`, `Placed.size`.
- Produces:
  - `enum Fit { Ok, NoRoom, NotAllowed }`, serialized camelCase
  - `struct ResizeTarget { size: Size, tile: Rect, fit: Fit, dpi_scale: f64 }`, `tile` being the card's rectangle in physical pixels
  - `Core::resize_target(&self, id: InstanceId, pointer: (i32, i32)) -> Option<ResizeTarget>`; `None` when locked, unknown or not resizable
  - `Core::resize_in_place(&mut self, id: InstanceId, size: Size) -> Result<(), Refusal>`: `Locked`, `UnknownInstance`, `BadValue` when not allowed, `NoRoom` when it covers another tile or leaves the grid

- [ ] **Step 1: Write the failing tests.**
  - The size is the pointer's distance from the tile's top-left in pitches, rounded, each clamped from 1 to the lesser of 8 and the cells left to the grid's edge. A pointer above and left of the tile, or on another monitor, stays within these.
  - A size not allowed is `NotAllowed` even when the place is also taken; an allowed one over another tile is `NoRoom`; the tile's own size is `Ok`.
  - At 75, 100 and 150 % on a 125 % screen, `tile` equals `Grid::tile_rect` for the shown cell.
  - `resize_in_place` to the size already shown stores nothing, for a reduced tile and for one parked on the primary screen: a plain click on the handle changes nothing.
  - `resize_in_place` keeps the cell shown and stores it with its monitor; on every refusal the settings are unchanged; a neighbour never moves.
  - Locking or removing the tile between the two calls refuses the second.
- [ ] **Step 2: Run** `cargo test -p berth-core resize`. Expected: FAIL to compile.
- [ ] **Step 3: Implement** the interfaces above.
- [ ] **Step 4: Run** the three commands of task 1, step 4. Expected: PASS.
- [ ] **Step 5: Commit** `feat: decide the size a dragged corner gives a tile`.

### Task 4: The views read the new sizes

**Files:**
- Modify: `packages/widgets/src/{snapshot,snapshotGuards,externalGuards,sizes,Tile,index}.ts(x)`, `apps/berth/src/lib/{ipc,manifests}.ts`, `apps/berth/src/views/pill/{SizePillWindow.tsx,pill.css}`, `views/menu/{SizeSegment.tsx,sizes.ts}`, `views/widget/{WidgetWindow,ExternalFrame,Unavailable}.tsx`, `views/settings/pages/Widgets.tsx`, with their tests; `tools/render/{shot,settings}.cjs`, whose fake snapshots take the new fields, with 1×4, 4×2 and 4×4 tiles in `shot.cjs`

**Interfaces:**
- Consumes: the `TileView` of task 2 on the wire: `{ id, kind, size, sizes, canGrow, resizable }`, sizes as `"2x1"`.
- Produces, in `sizes.ts`:
  - `type TileSize = \`${number}x${number}\``; `isTileSize(value: unknown): value is TileSize` (1 to 8 each, no leading zero)
  - `cellsOf(size: TileSize | WidgetSize): { cols: number; rows: number }`
  - `widgetSizeOf(size: TileSize): WidgetSize`: `large` from 2×2 up, else `wide` from two columns, else `small`
  - `sizeLabel(size: TileSize): string`, `"2×1"` with U+00D7; it replaces `SIZE_LABELS`
  - `tileDimensions(size: TileSize | WidgetSize): { width: number; height: number }`

- [ ] **Step 1: Write the failing tests.**
  - `widgetSizeOf`: 1x1, 1x4 → `small`; 2x1, 4x1 → `wide`; 2x2, 3x5 → `large`. `tileDimensions("1x4")` is 142 × 642; the three old names give today's values.
  - Guards: the blessed `snapshot.json` passes; a tile with `"wide"`, `"9x1"`, or without `sizes` or `resizable` does not.
  - Pill and menu: they show `tile.sizes` in the order given, press `tile.size`, disable a size missing from `canGrow` with « Pas de place sur cet écran »; a tile whose size is not in `sizes` presses none, and the menu's focus stop starts on its first size.
  - `registry`'s declared sizes equal `crates/berth-core/tests/fixtures/built-in-sizes.json`, as `sky-labels.json` is compared today.
  - A built-in widget draws `renderSize(manifest.sizes, widgetSizeOf(tile.size))`; an external one, its unavailable card and its failure card take the exact tile size.
- [ ] **Step 2: Run** `pnpm --filter @berth/widgets test` and `pnpm --filter @berth/app test`. Expected: FAIL.
- [ ] **Step 3: Implement.** Delete `offeredSizes`: the core decides. The pill's window already fits its card, so up to six sizes need no other change; check that `CardSize::clamped` allows their width (6 + 6 × 40 + 5 × 2 + 2 px) and tell Dev-Rust if not.
- [ ] **Step 4: Run** both suites, then `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm format:check`, `pnpm exec typedoc`. Expected: PASS.
- [ ] **Step 5: Commit** `feat: show tile sizes in grid cells`.

### Task 5: What a view receives

**Files:**
- Modify: `apps/berth/src/views/widget/FrameHost.tsx`, `apps/berth/src-tauri/frame/frame.js`, `examples/widgets/compte-a-rebours/{widget.json,view.js}`, `docs/external-widgets.md`, with the tests of `FrameHost`

**Interfaces:**
- Consumes: task 4.
- Produces: `render(tile, { size, cols, rows, width, height, now, settings, data, send })`, with `size = widgetSizeOf(...)`, `width = cols × 156 − 44`, `height = rows × 164 − 44`.

- [ ] **Step 1: Write the failing tests:** the `render` message of a 1×4 tile carries `size: "small", cols: 1, rows: 4, width: 112, height: 612`; its `tokens` include `--info`, `--success` and `--warning`; a size change alone sends a new message.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test`. Expected: FAIL.
- [ ] **Step 3: Implement**, passing the four fields through `frame.js`.
- [ ] **Step 4: Move the countdown** to `"format": 2` and `"sizes": { "min": "1x1", "max": "4x4" }`, laid out from `width` and `height`. Render it at 1×1, 2×1, 1×4, 2×2, 4×2 and 4×4, light and dark, and look at each: nothing cut, no scrollbar.
- [ ] **Step 5: Update the guide:** « widget.json » (`format`, both forms of `sizes`), « Les tailles » (the four fields, the old names, what happens on a small screen), « L'apparence » (the three colours), « Les messages » (the new line), and the full example, identical to the files.
- [ ] **Step 6: Run** the commands of task 4, step 4, and `cargo test -p berth-core --test examples_widgets`. Expected: PASS. **Commit** `feat: tell a view its size in cells and pixels`.

### Task 6: The handle, on the Rust side

**Files:**
- Create: `apps/berth/src-tauri/src/grip.rs` and `grip/{place,window}.rs`, `apps/berth/src-tauri/src/commands/grip.rs`, `apps/berth/src-tauri/capabilities/grip.json`
- Modify: `crates/berth-shell/src/drag.rs`, `crates/berth-shell/src/accent_frame.rs` and `accent_frame/paint.rs`, `apps/berth/src-tauri/src/{pill.rs,popup.rs,main.rs}`, `placement/preview.rs`, `build.rs`, `commands/{mod,allow_list}.rs`

**Interfaces:**
- Consumes: task 3.
- Produces:
  - `berth_shell::track_cursor(on_move: impl FnMut((i32, i32)) -> bool + Send + 'static, on_end: impl FnOnce(TrackEnd) + Send + 'static) -> bool`, `TrackEnd::{Released, Cancelled}`; it returns `false`, calling neither, when a drag already runs; `on_move` comes at every move and at least every 100 ms, and `false` from it cancels; Escape cancels, and so does a pointer Windows cannot give (a UAC prompt), which must never read as (0, 0); it shares `follow_cursor`'s single-drag guard
  - `FrameStyle.dashed: bool`: the stroke in dashes of 6 px and gaps of 4 px at 100 %, and no fill
  - the window `grip`, URL `index.html?view=grip&id=…&count=…`; event `berth://size-grip` `{ id, count }`
  - event `berth://resize-target`: `{ size: "2x4", fit: "ok" | "noRoom" | "notAllowed" }` during the gesture, `null` at its end
  - commands `show_size_grip(id, count)`, `size_grip_pointer(over)`, `widget_resize_grab(id)`, all three allowed to `grip` only

- [ ] **Step 1: Write the failing tests** (pure parts, like `pill/place.rs`):
  - `grip_rect(tile: Rect, dpi: f64)`: 30 × 30 logical pixels, 13 beyond the tile's right and bottom edges; at 100 %, tile (100, 100, 142, 150) gives (225, 233, 30, 30);
  - `pill_rect(tile: Rect, card: CardSize, dpi: f64, grip: Option<Rect>, work: Rect)`: centred on the bottom edge as today; with a grip, moved left until it ends 4 logical pixels before it; kept inside `work`; if it then still touches the grip, it straddles the tile's top edge instead, by the same overhang. Tested with cards of 3 and 6 sizes on 1×1 and 2×1 tiles, in the first and a middle column, at 75, 100 and 150 %: it never touches the grip nor leaves `work`;
  - `label_rect(target: Rect, dpi: f64)`: 180 × 30 logical pixels, centred on the target;
  - a dashed frame has clear pixels inside and both painted and clear pixels along each edge;
  - `track_cursor` ignores a second gesture while one runs, and a button already up ends it at once;
  - the allow-list test names the three commands.
- [ ] **Step 2: Run** `tools/win/berth-win cargo test -p berth -p berth-shell`. Expected: FAIL to compile.
- [ ] **Step 3: Show the handle with the pill:** the same `Hover` drives both, and the pointer on either keeps both. It shows only when the tile is `resizable`, is dismissed, follows a glide and is forgotten exactly like the pill, and never takes the focus. It is not dressed with glass: only its circle and its label are seen. A gesture under way holds the hover like an open menu does, so that no other tile's pill or handle opens meanwhile.
- [ ] **Step 4: Run the gesture:** `widget_resize_grab` hides the pill, then each `on_move` asks `resize_target` (`None`, as when the layout is locked or the tile gone, ends the gesture) and shows the existing preview frame on its `tile` (dashed unless `Ok`), with the `grip` window as the label centred on it. `Released` on `Ok` calls `resize_in_place` through `app::intent`, with `expect_moves`; everything else changes nothing. On every way out, the frame and the label go. The core's lock is never held while a window is moved.
- [ ] **Step 5: Run** `tools/win/berth-win cargo test --workspace` and `tools/win/berth-win cargo clippy --workspace --all-targets -- -D warnings`. Expected: PASS. **Commit** `feat: resize a tile by its corner`.

### Task 7: The handle, on screen

**Files:**
- Create: `apps/berth/src/views/grip/{GripWindow.tsx,GripWindow.test.tsx,grip.css}`
- Modify: `apps/berth/src/App.tsx`, `apps/berth/src/lib/ipc.ts`

**Interfaces:**
- Consumes: the events and commands of task 6, `sizeLabel` of task 4.
- Produces: `GripWindow({ id, count }: { id: number; count: number })`.

- [ ] **Step 1: Write the failing tests:** a primary press calls `widget_resize_grab` with the tile's id, another button does not; the pointer entering and leaving calls `size_grip_pointer`; the view asks `show_size_grip` once it listens and has drawn; a `resize-target` shows `2×4`, `2×4 · pas la place` or `2×4 · non prévue`; `null` brings the handle back.
- [ ] **Step 2: Run** `pnpm --filter @berth/app test`. Expected: FAIL.
- [ ] **Step 3: Implement** with the mockup's look (`.hd` and `.gh span`): a 30 px accent circle, the two-headed corner icon `M20 10v10H10M20 20L6 6`, `nwse-resize`; the label on `--at-card`, radius 8, 14 px, weight 600. No entrance under `data-motion="none"`. `aria-hidden`: the right-click menu is the keyboard's way.
- [ ] **Step 4: Run** the commands of task 4, step 4, and compare a render of both faces, light and dark, with the mockup. Expected: PASS. **Commit** `feat: draw the resize handle`.

### Task 8: Record and prove it

**Files:**
- Modify: `docs/adr/0010-open-widget-contract.md`, `docs/adr/0018-widget-menus-and-size-pill.md`, `docs/adr/0022-external-widgets.md`, `AGENTS.md` (sizes, `SETTINGS_VERSION`), `apps/berth/README.md`, `packages/widgets/README.md`, `crates/berth-core/README.md`
- Create: `docs/recette/2026-12-31-widget-sizes.md`

- [ ] **Step 1: Complete the ADRs:** sizes in cells and why the core owns what is allowed (0010), the handle as a window of its own that never moves the tile (0018), `format` 2 (0022).
- [ ] **Step 2: Write the acceptance list** for the owner, in French, each line with what must be seen: settings kept after the update, countdown from 1×1 to 4×4 by its handle, refusal over a neighbour, a size not allowed, Escape, locked layout, a click in the widget near the corner, pill and right click, 125 % screen, 75 and 150 % widgets.
- [ ] **Step 3: Run** every Linux command of `AGENTS.md`'s table that CI runs, then `tools/win/berth-win cargo test --workspace`. Expected: PASS; paste the counts in the task's result.
- [ ] **Step 4: Commit** `docs: record free tile sizes`. The coordinator then has the whole branch reviewed and asks the owner before any push.
