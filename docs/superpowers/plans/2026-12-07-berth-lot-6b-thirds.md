# Berth lot 6 bis — thirds for portrait screens — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** five new places, three thirds and two two-thirds, stacked on a portrait screen and side by side on a landscape one. They are reached by Ctrl Alt D F G R T, and on a portrait screen by dragging a window to its left or right edge.

**Architecture:** the lot 6 pattern, nothing new.
- `berth-core::placement` (pure) gets the geometry:
  - a new `thirds` module (screen orientation, the pieces along the split axis);
  - five `PlaceKey` variants;
  - portrait drag zones, in a new `edges` module split out of `drag.rs`.
- The app only maps five more chords (`placement/keys.rs`). Registration, the taken report, `place`, `place_on` and the preview are unchanged, because they already go through `PlaceKey::ALL` and `place_frame`.
- The view: the `PlaceKey` type, its runtime guard and the « Fenêtres » page.

**Tech Stack:** the same as lot 6: Rust 2021, Tauri 2.12, `windows` 0.62, React 19, TypeScript strict, Vitest 4. No new Windows API.

**Spec:** `docs/superpowers/specs/2026-12-06-berth-shell-design.md`, section « Fenêtres (demande du propriétaire) ». Its last line, « Reste à concevoir : grilles autres que moitiés et quarts », is what this lot answers.
- ADR: `docs/adr/0011-window-placement.md` (lot 6 Rulings 5, 6, 7, 9, 10, 12 and 15 still apply).
- Lot 6 bench: `docs/recette/lot-6.md`.
- Lot 6 plan, for the Rulings format: `docs/superpowers/plans/2026-12-07-berth-lot-6-windows.md`.
- Instructions: `CLAUDE.md`.

## Request

The owner, relayed by Nova, asked for a three-window layout for portrait screens. The owner's screens:
- primary: 3840 × 2160 at 125 %, at the origin, free zone `(0, 40, 3840, 2035)`, dock strip from y = 2075;
- portrait: 2160 × 3840 at 150 %, at x = −2160, free zone `(-2160, 48, 2160, 3792)`.

## Rulings (with their cost if wrong)

Rulings 1 to 8 are the owner's and Nova's decisions; 9 to 14 are the writer's.

1. **Thirds follow the screen's orientation.**
   - Portrait (bounds height > width): the thirds are stacked, and « first » is the top one.
   - Landscape: they sit side by side, and « first » is the left one.
   - The margin m is the same as for the other places: at the edges and between the windows.
   - Why: on a portrait screen, side-by-side thirds would be 700 px wide columns; stacked thirds are wide windows, each 1244 px high.
   - Cost if wrong: on a landscape screen, the same key gives a different shape from the portrait one. The page says so (Ruling 13).
2. **Five new places with five chords:**
   - three thirds: `FirstThird`, `MiddleThird`, `LastThird` on Ctrl Alt D, F, G;
   - two two-thirds: `FirstTwoThirds`, `LastTwoThirds` on Ctrl Alt R, T.
   - They are registered like the other Ctrl Alt chords, sit in `PlaceKey::ALL`, appear on the « Fenêtres » page, and can be reported as taken.
   - Why: macOS's Rectangle uses D F G E T, but Windows reports AltGr as Ctrl + right Alt, so a Ctrl Alt E hotkey fires on AltGr+E, which types « € » on the owner's AZERTY layout. R replaces E: it has no AltGr character on Belgian or French AZERTY, and it sits next to E and T.
   - Cost if wrong: if R carries an AltGr character on the owner's layout, that character is lost while Berth runs; the bench checks AltGr+R and AltGr+E (task 5, scenario 9; ADR 0011 scenario 20).
3. **Rounding.**
   - Along the split axis: `avail = len − 4m`, `base = avail / 3` (integer division), `r = avail % 3`.
   - The remainder `r` (0, 1 or 2 px) goes one pixel each to the last thirds, as the right half takes it today:
     - widths are `base`, `base + (r ≥ 2)`, `base + (r ≥ 1)`.
   - A two-thirds is exactly the union of its two thirds and the margin between them, so the pieces always tile the zone exactly.
   - Across the split axis: the whole zone minus 2m, as for a half.
   - At 150 %, m = 3·gap/2 is always a multiple of 3, and 3792 is too, so the portrait screen never has a remainder. The remainder cases are on the primary at 125 % (m = 2, 5, 7, 10, 17, 20, 22, 25).
   - Cost if wrong: one pixel of difference between thirds.
4. **Ctrl Alt ← → keep the left and right halves on a portrait screen too.**
   - They are predictable and the same on every screen; the thirds are the portrait answer.
   - A portrait half is 1057 px wide at 150 % (`left_half_on_the_portrait_screen_at_150`).
   - **To be reported to Nova.**
   - Cost if wrong: on a portrait screen, the halves stay narrow columns. Turning them into top and bottom halves would be one `Orientation` branch in `target_rect`.
5. **Mouse, on portrait screens only.**
   - A drag to the left or right edge band offers a third, chosen by the pointer's height: the top, middle or bottom third of the free zone (`free.h / 3`, integer).
   - The corners keep the quarters. A corner is the side band within the top or bottom 1/8 of the free zone's height (`free.h / 8`, integer).
   - The top edge keeps Fill; the bottom edge gives nothing.
   - A shared edge keeps the 400 ms dwell.
   - Landscape keeps today's behaviour unchanged (quarters within 1/4, the half between).
   - The preview uses `place_frame`, as today. All of this lives in `berth-core`, pure and tested.
   - Two-thirds have no mouse gesture.
   - Cost if wrong: the portrait halves can no longer be reached by mouse, only by Ctrl Alt ← →.
6. **Fixed-size windows centre in the third**, like the quarters (lot 6 Ruling 6, `fixed_in`). A maximized window is restored first, as in lot 6 (`restore_and_wait`, lot 6 Ruling 7). Neither needs new code: both come through `place_frame` and `place`.
7. **Docs.**
   - The spec's « Fenêtres » section gets the thirds, the keys and the portrait drag.
   - ADR 0011 gets the decision, the rounding, the limits and the bench scenarios.
   - The `berth-core` README follows.
8. **Settings schema: no change.** No new setting; `SETTINGS_VERSION` stays 5.
9. **Orientation is an argument of `target_rect`**, `Orientation::of(monitor.bounds)`, computed in `place_frame` and `zone_at`. It is not guessed from the free zone.
   - Why: Ruling 1 names the screen's bounds. A free zone can change shape with the dock or an app bar; the screen does not.
   - A square screen is landscape (`h > w` is strict).
   - Cost: every call of `target_rect` gains an argument. There are two outside its tests (`place_frame`, and the tests of `plan.rs`).
10. **The new variants go at the end of `PlaceKey::ALL`.** A chord's index is its place's (`keys::bindings`, `taken_places`), so the eight existing indices do not move. The serialized names are camelCase as before: `firstThird`, `middleThird`, `lastThird`, `firstTwoThirds`, `lastTwoThirds`.
11. **File splits** (CLAUDE.md, about 300 lines):
    - the thirds go into a new `placement/thirds.rs`; `zone.rs` (243 lines) gains only the variants and five `match` arms;
    - `drag.rs` (279 lines) is split first, by a move without change: `placement/edges.rs` takes `edge_px`, `DragZone` and `zone_at` with their tests, and `drag.rs` keeps `SHARED_EDGE_DWELL_MS`, `DragTracker` and `cancelled`;
    - the public names re-exported by `placement/mod.rs` do not change.
12. **Along a shared portrait edge, moving to another third restarts the dwell**, because the tracker's candidate is (screen, place), as for half to quarter today. Cost: the preview hides and comes back 400 ms later when the pointer slides from one third to the next along the edge shared with the primary. The outer left edge acts at once.
13. **« Fenêtres » page:** two more rows and one more caption, all in French:
    - « Tiers » / « Ctrl Alt D F G »;
    - « Deux tiers » / « Ctrl Alt R T »;
    - « Sur un écran vertical, les tiers s'empilent de haut en bas. », under the drag caption.
    - The mockup has no such rows. Cost: the page drifts from the mockup by two rows and one line.
14. **The snapshot guard learns the five names in the same task as the chords.** Otherwise one refused chord would put an unknown name in `windows.taken`, and `isSnapshot` would reject the whole snapshot.

## Decisions questioned

- **Ctrl Alt E (Ruling 2), resolved by the controller:** AltGr+E is « € » on the owner's AZERTY layout and Windows reports AltGr as Ctrl + right Alt, so E is replaced by R (Ruling 2 rewritten); the bench still checks AltGr+E and AltGr+R.

## Global Constraints

- Code, identifiers and doc comments in English. Text shown to the user in French, informal, exactly:
  - « Tiers » / « Ctrl Alt D F G »;
  - « Deux tiers » / « Ctrl Alt R T »;
  - « Sur un écran vertical, les tiers s'empilent de haut en bas. »;
  - the taken names: « Ctrl Alt D », « Ctrl Alt F », « Ctrl Alt G », « Ctrl Alt R », « Ctrl Alt T ».
- `berth-core` stays pure: it depends neither on `windows` nor on `tauri`. All `unsafe` code and every Win32 call stay in `crates/berth-shell`; this lot adds none.
- One file, one role; at or under about 300 lines (Ruling 11).
- `#![warn(missing_docs)]`; a `//!` at the head of each module, saying what it does not do; `///` on every public item; TSDoc on every exported TS symbol. A comment says why, never what.
- No settings change (Ruling 8).
- Rust runs only on Windows: `tools/win/berth-win cargo …` (there is no cargo in WSL). `tools/check.sh` passes before every commit.
- Commits in English, conventional style, ending with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. No push.
- Bench: lot 6's rules. Ask Nova for a slot, say « banc libre » after, never stop or replace the installed Berth, and give the debug settings back with the same sha256. Act only if `bt fg` names a window the bench created, checked by pid or hwnd.

## Review Focus

1. **A refused new chord reaches the view.**
   - Expected: the page names it; the snapshot is still accepted.
   - Test: `packages/widgets/src/snapshotGuards.test.ts` `the five thirds are known place names` (task 2).
2. **A margin where `len − 4m` is not divisible by 3** (gap 6 at 125 % gives m = 7 and r = 2).
   - Expected: the pieces still tile the zone to the pixel; thirds differ by at most 1 px.
   - Tests: `placement::thirds` `remainder_goes_to_the_last_thirds` and `pieces_tile_the_zone_exactly` (task 1).
3. **The pointer on a band boundary of the portrait edge** (the corner at 1/8, the thirds at 1/3 and 2/3), and **sliding along the shared right edge** from one third to another.
   - Expected: the documented piece on each side of every boundary; the dwell starts again on a new third.
   - Tests: `placement::edges` `portrait_side_band_gives_corners_then_thirds` and `portrait_shared_edge_waits_again_for_a_new_third` (task 3).
4. **A maximized window on the portrait screen, then Ctrl Alt D.**
   - Expected: it is restored first and lands on the top third.
   - Test: `placement::plan` `maximized_window_on_the_portrait_screen_takes_the_top_third` (task 2).
5. **AltGr+E and AltGr+R on the owner's layout while Berth runs.**
   - Expected: « € » and whatever AltGr+R gives are typed as before, and no window moves.
   - Not unit-testable; bench scenario 9 (task 5; ADR 0011 scenario 20).

---

## Files

| File | Role |
|---|---|
| `crates/berth-core/src/placement/thirds.rs` (new) | `Orientation`, the pieces along the split axis |
| `crates/berth-core/src/placement/zone.rs` | five `PlaceKey` variants, `target_rect` takes `Orientation` |
| `crates/berth-core/src/placement/plan.rs` | `place_frame` passes the screen's orientation |
| `crates/berth-core/src/placement/edges.rs` (new, moved from `drag.rs`) | `edge_px`, `DragZone`, `zone_at`, portrait side band |
| `crates/berth-core/src/placement/drag.rs` | `DragTracker`, `cancelled`, dwell |
| `crates/berth-core/src/placement/mod.rs` | modules, re-exports |
| `apps/berth/src-tauri/src/placement/keys.rs` | five chords |
| `apps/berth/src-tauri/src/placement.rs`, `placement/tests.rs` | doc comments without the count « eight », taken test |
| `packages/widgets/src/snapshot.ts`, `snapshotGuards.ts` (+ test) | `PlaceKey` type and guard |
| `apps/berth/src/views/settings/pages/Windows.tsx` (+ test) | rows, caption, taken names |
| spec, `docs/adr/0011-window-placement.md`, `crates/berth-core/README.md` | docs |
| `docs/recette/lot-6b.md` (new) | bench run |

---

### Task 1: Thirds geometry, pure

**Files:**
- Create: `crates/berth-core/src/placement/thirds.rs` (tests in-module)
- Modify: `crates/berth-core/src/placement/mod.rs` (`mod thirds;`, `pub use thirds::Orientation;`, the module list in `//!`)

**Interfaces:**
- Consumes: `crate::layout::Rect`.
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Orientation { Landscape, Portrait }`;
  - `impl Orientation { pub fn of(bounds: Rect) -> Orientation }`: `Portrait` when `bounds.h > bounds.w`, otherwise `Landscape`;
  - `pub(crate) fn span(zone: Rect, margin: i32, orientation: Orientation, first: usize, count: usize) -> Rect`. It returns the visible frame covering `count` thirds (1 or 2) starting at third `first` (0, 1 or 2) along the split axis: x for landscape, y for portrait. The rounding is Ruling 3's. Across the axis, the frame is the zone minus one margin each side. Width and height are never below 1.

- [ ] **Step 1: Write the failing tests** (in `thirds.rs`):

```rust
const Z: Rect = Rect { x: 0, y: 40, w: 3840, h: 2035 };              // primary free zone
const P: Rect = Rect { x: -2160, y: 48, w: 2160, h: 3792 };          // portrait free zone
fn r(x: i32, y: i32, w: i32, h: i32) -> Rect { Rect { x, y, w, h } }
fn all(z: Rect, m: i32, o: Orientation) -> [Rect; 5] {
    [span(z, m, o, 0, 1), span(z, m, o, 1, 1), span(z, m, o, 2, 1), span(z, m, o, 0, 2), span(z, m, o, 1, 2)]
}

#[test] fn orientation_comes_from_the_bounds() {
    assert_eq!(Orientation::of(r(0, 0, 3840, 2160)), Orientation::Landscape);
    assert_eq!(Orientation::of(r(-2160, 0, 2160, 3840)), Orientation::Portrait);
    assert_eq!(Orientation::of(r(0, 0, 1000, 1000)), Orientation::Landscape);
}
#[test] fn thirds_side_by_side_on_the_primary_at_125() {          // m = 12, r = 0
    assert_eq!(all(Z, 12, Orientation::Landscape), [
        r(12, 52, 1264, 2011), r(1288, 52, 1264, 2011), r(2564, 52, 1264, 2011),
        r(12, 52, 2540, 2011), r(1288, 52, 2540, 2011)]);
}
#[test] fn thirds_stacked_on_the_portrait_screen_at_150() {      // m = 15, r = 0
    assert_eq!(all(P, 15, Orientation::Portrait), [
        r(-2145, 63, 2130, 1244), r(-2145, 1322, 2130, 1244), r(-2145, 2581, 2130, 1244),
        r(-2145, 63, 2130, 2503), r(-2145, 1322, 2130, 2503)]);
}
#[test] fn remainder_goes_to_the_last_thirds() {
    // gap 6 at 125 %: m = 7, 3840 − 28 = 3812 = 3 × 1270 + 2
    assert_eq!(all(Z, 7, Orientation::Landscape), [
        r(7, 47, 1270, 2021), r(1284, 47, 1271, 2021), r(2562, 47, 1271, 2021),
        r(7, 47, 2548, 2021), r(1284, 47, 2549, 2021)]);
    // gap 4 at 125 %: m = 5, 3820 = 3 × 1273 + 1
    assert_eq!(span(Z, 5, Orientation::Landscape, 1, 1), r(1283, 45, 1273, 2025));
    assert_eq!(span(Z, 5, Orientation::Landscape, 2, 1), r(2561, 45, 1274, 2025));
}
#[test] fn pieces_tile_the_zone_exactly() {
    // for len in 3000..=3012, m in [0, 2, 5, 7, 10, 12, 15, 30], both orientations
    // (zone len × 1500 for landscape, 1500 × len for portrait); along the split axis:
    //   t0 starts at zone start + m; t0 end + m == t1 start; t1 end + m == t2 start;
    //   t2 end == zone end − m; 0 <= t1.len − t0.len <= 1; 0 <= t2.len − t1.len <= 1;
    //   span(0, 2) runs from t0 start to t1 end; span(1, 2) from t1 start to t2 end;
    // across it, every piece is the zone minus m each side.
}
#[test] fn margin_zero_thirds_touch() {
    let t = all(Z, 0, Orientation::Landscape);
    assert_eq!((t[0].x, t[0].w, t[1].x, t[2].x, t[2].x + t[2].w), (0, 1280, 1280, 2560, 3840));
}
#[test] fn tiny_zone_never_gives_an_empty_piece() {
    // zone 40 × 30, m = 30, both orientations: every span has w >= 1 and h >= 1
}
```

- [ ] **Step 2: Run them to see them fail.** `tools/win/berth-win cargo test -p berth-core placement::thirds`. Expected: FAIL, `span` and `Orientation` are not defined.
- [ ] **Step 3: Implement `Orientation::of` and `span`** in `thirds.rs`. Work on one axis as `(start, len)` and map it back to x or y by orientation, so both orientations share one computation. The `//!` says the module computes pieces and does not pick a screen or read the mouse.
- [ ] **Step 4: Run them to see them pass**, then `tools/check.sh`.
- [ ] **Step 5: Commit.** `feat(core): thirds geometry along the screen's orientation`

---

### Task 2: Five places by keyboard, end to end

**Files:**
- Modify: `crates/berth-core/src/placement/zone.rs`:
  - the variants, `ALL: [PlaceKey; 13]`;
  - `target_rect` takes `orientation`, with five arms that call `thirds::span`;
  - the existing tests pass `Orientation::Landscape` (the portrait half test passes `Portrait`).
- Modify: `crates/berth-core/src/placement/plan.rs` (`place_frame` computes `Orientation::of(monitor.bounds)`; tests).
- Modify: `apps/berth/src-tauri/src/placement/keys.rs` (five arms, test vector, doc « the eight Ctrl Alt ones » becomes « every Ctrl Alt one »).
- Modify: `apps/berth/src-tauri/src/placement.rs` (the doc comments of `start` lose the count « eight »), `placement/tests.rs`.
- Modify: `packages/widgets/src/snapshot.ts`, `packages/widgets/src/snapshotGuards.ts`, `snapshotGuards.test.ts`.
- Modify: `apps/berth/src/views/settings/pages/Windows.tsx`, `Windows.test.tsx`.

**Interfaces:**
- Consumes: `Orientation`, `thirds::span` (task 1).
- Produces:
  - `PlaceKey::{FirstThird, MiddleThird, LastThird, FirstTwoThirds, LastTwoThirds}`, appended to `PlaceKey::ALL` in that order (Ruling 10);
  - `pub fn target_rect(key: PlaceKey, zone: Rect, margin: i32, orientation: Orientation, frame: Rect) -> Rect`. The thirds map to `span(…, first, count)`: (0, 1), (1, 1), (2, 1), (0, 2), (1, 2). The halves, quarters, Fill and Center ignore `orientation` (Ruling 4);
  - `place_frame` and `plan_move` keep their signatures;
  - chords: `FirstThird` 0x44 (D), `MiddleThird` 0x46 (F), `LastThird` 0x47 (G), `FirstTwoThirds` 0x52 (R), `LastTwoThirds` 0x54 (T). Source: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>;
  - TS: `PlaceKey` gains `"firstThird" | "middleThird" | "lastThird" | "firstTwoThirds" | "lastTwoThirds"`, and `PLACE_KEYS` lists them.

- [ ] **Step 1: Write the failing Rust tests.**

```rust
// zone.rs
#[test] fn thirds_follow_the_orientation_given() {
    let p = portrait().work;
    assert_eq!(target_rect(PlaceKey::FirstThird, p, 15, Orientation::Portrait, p),
               Rect { x: -2145, y: 63, w: 2130, h: 1244 });
    assert_eq!(target_rect(PlaceKey::LastTwoThirds, Z, 12, Orientation::Landscape, F),
               Rect { x: 1288, y: 52, w: 2540, h: 2011 });
}
#[test] fn halves_ignore_the_orientation() {
    let p = portrait().work;
    for key in [PlaceKey::LeftHalf, PlaceKey::RightHalf, PlaceKey::TopLeft, PlaceKey::Fill] {
        assert_eq!(target_rect(key, p, 15, Orientation::Portrait, p),
                   target_rect(key, p, 15, Orientation::Landscape, p), "{key:?}");
    }
}
// extend tiny_zone_never_gives_an_empty_rect to both orientations (it already walks PlaceKey::ALL)
#[test] fn new_place_keys_serialize_in_camel_case() {
    // FirstThird → "firstThird", MiddleThird → "middleThird", LastThird → "lastThird",
    // FirstTwoThirds → "firstTwoThirds", LastTwoThirds → "lastTwoThirds"
}

// plan.rs
#[test] fn place_frame_reads_the_orientation_of_the_screen() {
    let f = Rect { x: -2000, y: 500, w: 800, h: 600 };
    assert_eq!(place_frame(PlaceKey::FirstThird, &portrait(), Some(DOCK), 10, f, true),
               Rect { x: -2145, y: 63, w: 2130, h: 1244 });
    assert_eq!(place_frame(PlaceKey::FirstThird, &primary(), Some(DOCK), 10, f, true),
               Rect { x: 12, y: 52, w: 1264, h: 2011 });
}
#[test] fn a_fixed_size_window_centres_in_the_third() {
    let f = Rect { x: -2000, y: 500, w: 800, h: 600 };
    assert_eq!(place_frame(PlaceKey::FirstThird, &portrait(), Some(DOCK), 10, f, false),
               Rect { x: -1480, y: 385, w: 800, h: 600 });
}
#[test] fn maximized_window_on_the_portrait_screen_takes_the_top_third() {
    // window (-2169, 39, 2178, 3810), frame = portrait().work, resizable, maximized,
    // monitors [primary(), portrait()], gap 10:
    let mv = plan_move(PlaceKey::FirstThird, &st, &ms, Some(DOCK), 10).unwrap();
    assert!(mv.restore_first);
    assert_eq!(mv.outer, outer_for(Rect { x: -2145, y: 63, w: 2130, h: 1244 }, st.window, st.frame));
}
```

```rust
// apps/berth/src-tauri/src/placement/keys.rs: every_place_has_its_own_ctrl_alt_chord
assert_eq!(keys, vec![0x25, 0x27, 0x26, 0x28, 0x55, 0x49, 0x4A, 0x4B, 0x44, 0x46, 0x47, 0x52, 0x54]);
// and no two places share a chord (sort, dedup, same length)

// placement/tests.rs: the_taken_indices_name_their_places
assert_eq!(taken_places(&[0, 7, 8, 12, 40]),
           vec![PlaceKey::LeftHalf, PlaceKey::BottomRight, PlaceKey::FirstThird, PlaceKey::LastTwoThirds]);
```

- [ ] **Step 2: Write the failing TS tests.**

```ts
// packages/widgets/src/snapshotGuards.test.ts
test("the five thirds are known place names", () => {
  const taken = ["firstThird", "middleThird", "lastThird", "firstTwoThirds", "lastTwoThirds"];
  expect(isSnapshot({ ...fixture, windows: { taken } })).toBe(true);
  expect(isSnapshot({ ...fixture, windows: { taken: ["secondThird"] } })).toBe(false);
});

// Windows.test.tsx, "shortcuts are listed as in the mockup": rows become
//   ["Moitié gauche, moitié droite", "Ctrl Alt ← →"], ["Remplir", "Ctrl Alt ↑"],
//   ["Centrer", "Ctrl Alt ↓"], ["Quarts", "Ctrl Alt U I J K"],
//   ["Tiers", "Ctrl Alt D F G"], ["Deux tiers", "Ctrl Alt R T"]
// and the caption "Sur un écran vertical, les tiers s'empilent de haut en bas." is shown.
test("taken thirds are named", () => {
  render(<Windows settings={settingsWith()} windows={{ taken: ["firstThird", "lastTwoThirds"] }} />);
  expect(screen.getByText("Déjà utilisés par une autre application : Ctrl Alt D, Ctrl Alt T.")).toBeTruthy();
});
```

- [ ] **Step 3: Run them to see them fail.**
  - `tools/win/berth-win cargo test -p berth-core placement`: FAIL, the variants and the `target_rect` argument are missing.
  - `pnpm --filter @berth/widgets test` and `pnpm --filter @berth/app test -- Windows`: FAIL.
- [ ] **Step 4: Implement.**
  - Each variant's `///`: « Top third on a portrait screen, left third otherwise. », and likewise for the others.
  - `KEYS` in `Windows.tsx` gains the five names. It is a `Record<PlaceKey, string>`, so `tsc` catches a missing one.
  - No change to `drag.rs` in the app, `preview.rs`, `win_arrows.rs` or `foreground/action.rs`.
- [ ] **Step 5: Run them to see them pass**, then `tools/check.sh`.
- [ ] **Step 6: Commit.** `feat(placement): thirds and two-thirds on Ctrl Alt D F G R T`

---

### Task 3: Portrait drag zones, pure

**Files:**
- Create: `crates/berth-core/src/placement/edges.rs`. It takes, unchanged, `edge_px`, `DragZone`, `contains` and `zone_at`, with the tests `edge_width_follows_the_scale`, `portrait_left_edge_is_outer`, `quarters_are_taken_on_the_free_zone_not_the_screen`, `shared_edges_are_those_another_screen_touches_at_the_pointer` and `a_pointer_outside_every_screen_has_no_zone`.
- Modify: `crates/berth-core/src/placement/drag.rs` (keeps the tracker, the dwell and `cancelled`; imports `zone_at` and `DragZone` from `edges`), `mod.rs` (same public re-exports; the `//!` names `edges`).

**Interfaces:**
- Consumes: `Orientation` (task 1), `PlaceKey` thirds (task 2), `free_zone`.
- Produces: the same public items as before (`edge_px`, `zone_at`, `DragZone`, `DragTracker`, `SHARED_EDGE_DWELL_MS`, `cancelled`). Plus a private helper in `edges.rs`:
  - `fn side_key(left: bool, y: i32, free: Rect, orientation: Orientation) -> PlaceKey`;
  - **Landscape:** as today (quarter within `free.h / 4` of the top or bottom, the half between).
  - **Portrait:**
    - corner quarter when `y < free.y + free.h / 8` or `y >= free.y + free.h − free.h / 8`;
    - otherwise `FirstThird` when `y < free.y + free.h / 3`, `MiddleThird` when `y < free.y + 2 * (free.h / 3)`, else `LastThird`.
  - `zone_at`'s doc comment states both.

- [ ] **Step 1: Move without change.** Split `drag.rs` into `edges.rs` and `drag.rs` as listed. Run `tools/win/berth-win cargo test -p berth-core placement`: the same tests pass. Check that both files are at or under 300 lines.
- [ ] **Step 2: Write the failing tests** (portrait free zone `(-2160, 48, 2160, 3792)`: `h/8 = 474`, `h/3 = 1264`; left band `x < -2148`, right band `x >= -12`):

```rust
// edges.rs
#[test] fn portrait_side_band_gives_corners_then_thirds() {
    let m = ms();
    let at = |y| zone_at((-2158, y), &m, Some(DOCK)).map(|z| z.key);
    assert_eq!(at(521), Some(PlaceKey::TopLeft));
    assert_eq!(at(522), Some(PlaceKey::FirstThird));
    assert_eq!(at(1311), Some(PlaceKey::FirstThird));
    assert_eq!(at(1312), Some(PlaceKey::MiddleThird));
    assert_eq!(at(2575), Some(PlaceKey::MiddleThird));
    assert_eq!(at(2576), Some(PlaceKey::LastThird));
    assert_eq!(at(3365), Some(PlaceKey::LastThird));
    assert_eq!(at(3366), Some(PlaceKey::BottomLeft));
}
#[test] fn portrait_right_edge_is_shared_with_the_primary() {
    let z = zone_at((-3, 1900), &ms(), Some(DOCK)).unwrap();
    assert_eq!((z.monitor, z.key, z.shared_edge), (1, PlaceKey::MiddleThird, true));
    assert_eq!(zone_at((-3, 300), &ms(), Some(DOCK)).map(|z| z.key), Some(PlaceKey::TopRight));
}
#[test] fn portrait_top_edge_fills_and_bottom_edge_gives_nothing() {
    assert_eq!(zone_at((-1000, 2), &ms(), Some(DOCK)).map(|z| z.key), Some(PlaceKey::Fill));
    assert_eq!(zone_at((-1000, 3835), &ms(), Some(DOCK)), None);
}
#[test] fn landscape_never_offers_a_third() {
    // primary, x = 3836, every 7th y of its free zone: the key is TopRight, RightHalf or BottomRight
}

// drag.rs
#[test] fn portrait_shared_edge_waits_again_for_a_new_third() {
    let mut t = DragTracker::new(F);
    assert_eq!(key(&mut t, (-3, 1900), 0), None);
    assert_eq!(key(&mut t, (-3, 1900), 400), Some(PlaceKey::MiddleThird));
    assert_eq!(key(&mut t, (-3, 1000), 450), None);
    assert_eq!(key(&mut t, (-3, 1000), 850), Some(PlaceKey::FirstThird));
}
```

- [ ] **Step 3: Run them to see them fail.** `tools/win/berth-win cargo test -p berth-core placement`. Expected: the portrait tests FAIL (they get `LeftHalf`, `RightHalf` or a quarter at 1/4); `landscape_never_offers_a_third` and the moved tests PASS.
- [ ] **Step 4: Implement `side_key`** and call it from `zone_at` with `Orientation::of(m.bounds)`. The shared-edge logic stays as it is.
- [ ] **Step 5: Run them to see them pass**, then `tools/check.sh`. Every lot 6 drag test passes unchanged.
- [ ] **Step 6: Commit.** `feat(core): portrait screens offer thirds at their side edges`

---

### Task 4: Docs

**Files:**
- Modify: `docs/superpowers/specs/2026-12-06-berth-shell-design.md`:
  - « Fenêtres »: in the keyboard bullet, add « tiers (Ctrl Alt D F G) et deux tiers (Ctrl Alt R T), empilés de haut en bas sur un écran vertical, côte à côte sinon ».
  - In the mouse bullet, add: « sur un écran vertical, le bord gauche ou droit propose le tiers à hauteur du pointeur ; les coins (le huitième haut et bas) gardent les quarts ».
  - Replace « Reste à concevoir : grilles autres que moitiés et quarts. » with « Ctrl Alt ← → restent des moitiés gauche et droite sur un écran vertical. Détail : ADR 0011. ».
  - Lots table: a row « 6 bis | Tiers pour les écrans verticaux ».
- Modify: `docs/adr/0011-window-placement.md`:
  - status line: lot 6 bis;
  - « Keyboard »: « the eight Ctrl Alt chords » becomes « the Ctrl Alt chords »;
  - a new « ### Thirds (lot 6 bis) » section under Decision: Rulings 1 to 5 and 9, the rounding with the 125 % and 150 % values, Ruling 4 as reported to Nova;
  - « Mouse »: the portrait side band;
  - « Out of this lot »: drop « grids other than halves and quarters »;
  - « Limits »: portrait halves stay columns; two-thirds have no mouse gesture; a dwell restarts between thirds on a shared edge; Ctrl Alt R chosen over E because of AltGr+E (€);
  - « To measure on the bench »: scenarios 16 to 20 below.
- Modify: `crates/berth-core/README.md`, the « Window placement » paragraph:
  - `PlaceKey` lists the thirds and two-thirds;
  - `Orientation` (portrait when taller than wide);
  - `target_rect` takes it;
  - `edges` (`zone_at`, portrait side band) beside `drag` (`DragTracker`).

- [ ] **Step 1: Write the three docs.**
- [ ] **Step 2: Check them.** `tools/win/berth-win cargo doc -p berth-core --no-deps` with no warning, and `tools/check.sh`.
- [ ] **Step 3: Commit.** `docs: thirds for portrait screens in the spec, ADR 0011 and the core README`

ADR scenarios to add (the bench runs them in task 5):
16. Ctrl Alt D F G R T on the primary: the frames of Ruling 3 at m = 12; then gap 6 (m = 7), Ctrl Alt F and G: `(1284, 47, 1271, 2021)` and `(2562, 47, 1271, 2021)`.
17. The same five on the portrait screen at m = 15.
18. The fixed-size window, Ctrl Alt D on the portrait screen: centred in the top third. A maximized test window, Ctrl Alt F: restored, then the middle third.
19. Portrait drag:
    - outer left edge at three heights: the three thirds, with the preview;
    - the two corners: the quarters;
    - the top: Fill;
    - the shared right edge: a third only after the dwell.
20. Landscape drags unchanged: the primary's right edge gives the half and the corner quarters, as in scenario 7. AltGr+E types « € » and AltGr+R types what it typed before Berth, in a bench text box.

---

### Task 5: Bench run on Windows

**Files:**
- Create: `docs/recette/lot-6b.md`, `docs/recette/captures/lot-6b/l6b-*.png`
- Modify: `docs/adr/0011-window-placement.md` (« Bench results » for scenarios 16 to 20)

**Preparation** (lot 6's, shortened):
- Ask Nova for a slot, and warn the owner that the mouse and keyboard will move on their own.
- Save the debug `settings.json` (sha256). Read `SPI_GETWINARRANGING` and `bt mon`.
- `tools/win/berth-win sync`, then `tools/win/berth-win run` (the debug build only).
- Test windows, all created by the bench (WinForms through PowerShell, per-monitor v2, lot 6 finding 1). Note their pid and hwnd:
  - `berth-lot6b-test`: resizable, titled, with a TextBox for scenario 9;
  - `berth-lot6b-fixed`: `FixedDialog`, 800 × 600.
- **Before every key or drag**, `bt fg` must return the hwnd of a bench window. Otherwise, stop. After a key, put the foreground window back as it was.
- Measure each frame with the probe (`probe --window <hwnd>`, visible frame).

**Scenarios** (expected visible frame `(x, y, w, h)`):
1. Primary, m = 12, test window, Ctrl Alt:
   - D `(12, 52, 1264, 2011)`;
   - F `(1288, 52, 1264, 2011)`;
   - G `(2564, 52, 1264, 2011)`;
   - R `(12, 52, 2540, 2011)`;
   - T `(1288, 52, 2540, 2011)`.
2. Gap 6 (m = 7) through the debug settings: F `(1284, 47, 1271, 2021)`, G `(2562, 47, 1271, 2021)`. Then set the gap back to 10.
3. Portrait, m = 15:
   - D `(-2145, 63, 2130, 1244)`;
   - F `(-2145, 1322, 2130, 1244)`;
   - G `(-2145, 2581, 2130, 1244)`;
   - R `(-2145, 63, 2130, 2503)`;
   - T `(-2145, 1322, 2130, 2503)`.
4. `berth-lot6b-fixed` on the portrait screen, Ctrl Alt D: its own size, centred in the top third (for 800 × 600: `(-1480, 385, 800, 600)`).
5. Test window maximized on the portrait screen, then Ctrl Alt F: restored, then `(-2145, 1322, 2130, 1244)`.
6. Portrait drag by the title bar (`bt drag`, ending at x = −2158):
   - y = 900, 1900 and 3000 give the three thirds of scenario 3. Capture the preview during the drag once.
   - y = 300 gives TopLeft `(-2145, 63, 1057, 1873)`.
   - y = 3600 gives BottomLeft `(-2145, 1951, 1057, 1874)`.
   - The top edge gives Fill `(-2145, 63, 2130, 3762)`.
7. Shared right edge of the portrait screen (x = −3, y = 1900): nothing before 400 ms of stillness, then the middle third.
8. Landscape unchanged, on the primary's right edge:
   - y = 1000 gives the half `(1926, 52, 1902, 2011)`;
   - y = 100 gives TopRight `(1926, 52, 1902, 999)`;
   - the top gives Fill `(12, 52, 3816, 2011)`.
9. AltGr on every placement key and on E, in the test window's TextBox, only while `bt fg` is that window: AltGr+E (`bt key A2 A5 45`), then D F G R T and U I J K (`bt key A2 A5 <vk>`). Compare each character typed with Berth stopped and with Berth running (Nova: no AltGr character may be lost on Belgian AZERTY), and check the window stays put.
   - If a character is lost, record it, stop the lot there and report to Nova.
   - If any of the five chords is refused, capture the « Fenêtres » page naming it.

- [ ] **Step 1: Run the scenarios and capture.** Crop the captures so they show none of the owner's data.
- [ ] **Step 2: Put everything back.**
  - `tools/win/berth-win stop`, then the debug `berth.exe --restore`.
  - The debug settings have the same sha256.
  - `SPI_GETWINARRANGING` and `bt mon` are as read before.
  - Close the test windows.
  - Tell Nova « banc libre ».
- [ ] **Step 3: Write `docs/recette/lot-6b.md`.** Say what was measured and what was not. Report the results in ADR 0011's « Bench results ».
- [ ] **Step 4: Commit.** `docs: lot 6 bis acceptance run`
