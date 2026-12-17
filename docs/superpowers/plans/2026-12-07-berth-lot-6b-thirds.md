# Berth lot 6 bis — thirds for portrait screens — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** five new places, three thirds and two two-thirds, stacked on a portrait screen and side by side on a landscape one. They are reached by Ctrl Alt D F G R T, and on a portrait screen by dragging a window to its left or right edge. Then (tasks 6 to 9), holding Ctrl during a drag shows spatial drop zones on the pointer's screen: the two halves on a landscape screen, the three thirds and the top and bottom halves on a portrait one (Ruling 27).

**Architecture:** the lot 6 pattern, nothing new.
- `berth-core::placement` (pure) gets the geometry:
  - a new `thirds` module (screen orientation, the pieces along the split axis);
  - five `PlaceKey` variants;
  - portrait drag zones, in a new `edges` module split out of `drag.rs`.
- The app only maps five more chords (`placement/keys.rs`). Registration, the taken report, `place`, `place_on` and the preview are unchanged, because they already go through `PlaceKey::ALL` and `place_frame`.
- The view: the `PlaceKey` type, its runtime guard and the « Fenêtres » page.

**Tech Stack:** the same as lot 6: Rust 2021, Tauri 2.12, `windows` 0.62, React 19, TypeScript strict, Vitest 4. Tasks 1 to 4 use no new Windows API; tasks 7 and 8 add `GetAsyncKeyState` on two more keys, `UpdateLayeredWindow` and `CreateDIBSection`, all in `berth-shell`.

**Spec:** `docs/superpowers/specs/2026-12-06-berth-shell-design.md`, section « Fenêtres (demande du propriétaire) ». Its last line, « Reste à concevoir : grilles autres que moitiés et quarts », is what this lot answers.
- ADR: `docs/adr/0011-window-placement.md` (lot 6 Rulings 5, 6, 7, 9, 10, 12 and 15 still apply).
- Lot 6 bench: `docs/recette/lot-6.md`.
- Lot 6 plan, for the Rulings format: `docs/superpowers/plans/2026-12-07-berth-lot-6-windows.md`.
- Instructions: `CLAUDE.md`.

## Request

The owner, relayed by Nova, asked for a three-window layout for portrait screens. The owner's screens:
- primary: 3840 × 2160 at 125 %, at the origin, free zone `(0, 40, 3840, 2035)`, dock strip from y = 2075;
- portrait: 2160 × 3840 at 150 %, at x = −2160, free zone `(-2160, 48, 2160, 3792)`.

### Second request: drop zones under Ctrl (tasks 6 to 9)

The owner, relayed by Nova: while a window is dragged by its title bar, holding Ctrl (at any time during the drag) shows drop zones over the pointer's screen, with the margin. The hovered zone shows the preview; releasing the button in a zone places the window there; releasing Ctrl first hides the zones and gives back the normal edge drag; Esc cancels (release Ctrl first, Ruling 30). The owner chose **spatial** zones: each zone is drawn where the window will land, hovering it shows exactly its final place, and the zones do not overlap. The selection rule was the controller's (Ruling 16); the owner then reduced the set (Ruling 27). Mockup: `docs/mockups/drag-zones.md` (bands, both screens, test points).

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

Rulings 15, 16 and 18 are the owner's and the controller's decisions for the second request; 17 and 19 to 26 are the writer's. Rulings 27 to 30 amend them after the owner reduced the set; a superseded Ruling stays, marked so, for the record.

15. **Spatial drop zones under Ctrl** (owner).
    - Each zone lies inside the frame it gives, margin included, and the zones tile the free zone of the pointer's screen without overlapping: every point of the free zone belongs to exactly one zone (the first-match order of Ruling 27 makes them disjoint by construction).
    - The hovered zone is filled, and the preview plate sits on the exact final frame, `place_frame`, as for the edge drag.
    - Why: the owner wants to see where the window lands before letting go, and to aim at that place rather than at a menu of targets.
    - ~~Cost if wrong: the narrow bands (48 and 64 logical px) need some aim; widening them is four constants in `placement/drop.rs`.~~ Superseded by Rulings 27 and 28: one band is left, 240 logical px, one constant.
16. **Superseded by Ruling 27 (corners, `Fill` and the two-thirds bands are gone).** **The selection rule** (controller). `u` runs along the split axis (x on landscape, y on portrait), `v` across it; physical px = `round(logical × scale)`. First match wins:
    1. outside the free zone: `None`;
    2. within C = 120 of a vertical **and** a horizontal edge: that corner's quarter;
    3. within T = 48 of the top: `Fill`, both orientations;
    4. `c − H <= u < c + H`, H = 32, `c = start + len / 2`: the half on the pointer's side (`u < c` gives the first); landscape `LeftHalf` / `RightHalf`, portrait `TopHalf` / `BottomHalf`;
    5. `b_k − W <= u < b_k + W`, W = 24, `b_k` the centre of the margin gap between third k and third k + 1 (end of third k + `margin / 2`): `FirstTwoThirds`, `LastTwoThirds`;
    6. otherwise the third containing `u`: before `b_0`, before `b_1`, after.
    - `Center` stays keyboard-only.
    - The writer's reading of « within » and of `|u − c| < 32`: half-open intervals, `x < zone.x + C`, `x >= zone.x + zone.w − C`, `c − H <= u < c + H`. Each band is then exactly 2H (or C, T, 2W) pixels, as the controller's « 64 px wide » says; the literal `|u − c| < 32` would give 63.
    - The gap centre lies inside its band at every margin: m ≤ ⌊24 × scale⌋ (gap at most 24), so m / 2 < W.
    - Cost if wrong: a one-pixel shift at a band edge; the mockup's test points pin every edge.
17. **`drop_zone` takes the margin.** Still holds under Ruling 27: `b_0` and `b_1` remain the centres of the margin gaps, now as the edges between thirds on a portrait screen. The signature is `drop_zone(cursor, zone, margin, orientation, dpi_scale)`, one argument more than the controller's sketch, because Ruling 16 step 5 places `b_k` on the margin gap, which moves with the margin (at m = 12 on the primary, `b_0` = 1282 against 1280 without it). Cost: one argument; the callers already hold `margin_px`.
18. **Two new places, `TopHalf` and `BottomHalf`** (controller).
    - Appended to `PlaceKey::ALL` after the thirds (indices 13 and 14), with no keyboard chord. Serialized `topHalf`, `bottomHalf`.
    - Frames: the free zone's height split as the left and right halves split its width: `half_h = (h − 3m) / 2`, the remainder to the bottom half; full width minus 2m. They ignore the orientation, like the other halves; only `drop_zone` on a portrait screen gives them.
    - Owner's portrait screen at m = 15: `TopHalf (-2145, 63, 2130, 1873)`, `BottomHalf (-2145, 1951, 2130, 1874)`.
    - Cost if wrong: `PlaceKey` no longer means « a place with a chord ». Ruling 19 deals with it.
19. **A place without a chord.**
    - `keys::chord` returns `Option<Chord>` (`None` for the two halves) and `bindings` keeps the places that have one. The two halves sit last, so a chord's index is still its place's (Ruling 10 holds) and `taken_places` is unchanged.
    - The « none registered » path names `keys::chorded()`, the places that have a chord, rather than `PlaceKey::ALL`.
    - TS: `PlaceKey` gains `"topHalf" | "bottomHalf"` and the guard accepts them (controller). `Windows.tsx`'s `KEYS` becomes `Record<PlaceKey, string | null>` with `null` for both, so `tsc` still catches a place left out, and the « Déjà utilisés » line names only the non-null ones (and shows nothing when none is left).
    - Cost if wrong: every exhaustive `match` on `PlaceKey` gains two arms; today only `keys::chord` and `target_rect`.
20. **Ctrl is read by polling, in the existing cursor thread; no new keyboard hook.**
    - The `placement-drag` thread already wakes every 16 ms during a move loop to read the cursor and the button; it also reads Ctrl with `GetAsyncKeyState`, and posts the three together.
    - Why: a polled key state never sees or holds a keystroke, so Berth cannot swallow Ctrl or slow anyone's typing; a low-level hook would sit in every keystroke of the system, and Windows silently removes one that misses `LowLevelHooksTimeout`. It costs nothing outside a move loop, where the thread does not run. Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getasynckeystate>.
    - AltGr is Ctrl + right Alt to Windows, so Ctrl counts only while right Alt is up (`VK_CONTROL` down, `VK_RMENU` up).
    - Cost if wrong: up to 16 ms between the press and the zones; Ctrl held together with right Alt never shows them.
21. **While Ctrl is held, the drop zones replace the edges.**
    - `DragTracker::update_zones` answers with the drop zone of the pointer's screen, at once, with no dwell, and forgets the edge candidate; when Ctrl goes up, `update` starts the edge dwell from zero.
    - A drop with Ctrl held places the window in the hovered zone; outside the free zone (on the bar, on the dock strip) nothing is placed.
    - A resize loop never shows zones (same rule as the edges).
    - Cost if wrong: with Ctrl, crossing to the neighbour screen changes the target at once; the zones follow the pointer, so this is seen.
22. **Esc: Berth adds nothing.** Amended by Ruling 30: the way to cancel is to release Ctrl, then press Esc. Windows ends its move loop on Esc and puts the window back; Berth receives the end, `cancelled(start, end)` holds, nothing is placed, and the session's end closes the zones and hides the preview. Berth logs « placement drag: cancelled » when a zone was active, so the bench can see it.
    - Esc while Ctrl is held is Ctrl+Esc, the Start shortcut. Berth reads neither key and intercepts nothing; the bench records what opens (bench scenario 13).
    - A drag that ends exactly on its start frame still counts as cancelled (lot 6).
    - Cost if wrong: if Ctrl+Esc opens a Start menu, cancelling with Ctrl held opens it too; the fix would be a keyboard hook, which Ruling 20 rejects.
23. **The overlay: the preview's plate for the hovered frame, and a native layered window for the outlines; no webview.**
    - The hovered zone's exact frame is the existing preview (`placement/preview.rs`, `Plate`), unchanged.
    - The outlines are a new `berth_shell::ZoneLayer`: a `WS_POPUP` window with `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`, covering the free zone of the pointer's screen, its pixels given by `UpdateLayeredWindow` from a buffer that safe Rust paints (outlines, hovered zone filled). It never uses `SetWindowRgn`.
    - Why not a webview: the zones need no text (they are spatial, and the plate shows the place); one webview moved between the 125 % and 150 % screens gets `WM_DPICHANGED` and is resized by tao behind Berth's back; a hidden webview costs a renderer for a feature used a few seconds at a time. A layered window works in physical pixels, needs no DPI handling and shows in the same 16 ms tick. Why not a `Plate`: a plate only wears DWM's acrylic, it cannot draw a line.
    - Z-order: the dragged window, then the layer, then the plate (placed below the layer), so the outlines show over the acrylic.
    - Life: opened at the first Ctrl of a session, hidden when Ctrl goes up, destroyed at the session's end (including a lost end), at exit (`drag::stop`), and by Windows with the process: a crash takes it along, as it takes the plate.
    - Cost if wrong: no labels; if the owner wants text in the zones, a webview replaces the layer. The buffer is the free zone's size (31 MB at 3840 × 2035), painted again only when the screen or the hovered zone changes.
24. **The cells of the drawing are pure.** Amended by Ruling 27: the cuts are along `u` only (landscape: `c`; portrait: `b_0`, `c − H`, `c`, `c + H`, `b_1`, sorted and clipped to the zone), so each cell spans the whole zone across the axis. `berth-core` cuts the free zone along every band edge into rectangles (`drop_cells`), each uniform for `drop_zone`, and says which sides border another zone or the zone's edge. The app only paints them. The stroke is 2 logical px inside each cell (`round(2 × scale)`), white at 70 % alpha; the hovered zone's cells are filled white at 15 %. (Superseded: outlines are now the accent at 50 % with rounded corners and nothing is filled; see ADR 0011.) Cost if wrong: faint outlines on a light wallpaper; the colours are two constants in `placement/zones.rs`.
25. **Superseded by Ruling 29 (the bands no longer keep their order on the smallest zone).** **The smallest supported zone is 640 × 480 logical px** (and 480 × 640 on portrait), gap 0 to 24. There the bands keep their order along `u` (Ruling 16), which the tests check. Below it, the first-match order still gives one place per point, but a band may vanish. Cost if wrong: on a smaller zone, some place cannot be reached by Ctrl drag (the keyboard still reaches it).
26. **« Fenêtres » page: one more caption**, under the drag caption: « Ctrl maintenu pendant le glisser affiche les zones où poser la fenêtre. » Not in the settings mockup. No setting (Ruling 8 holds).
27. **Ruling: reduced drop-zone set — owner's decision** (« Garde uniquement /2 sur paysage et /3 et /2 sur portrait »), replacing Ruling 16. `drop_zone(cursor, zone, margin, orientation, dpi_scale)`, bounds half-open:
    1. outside the free zone: `None`;
    2. landscape, `u = x`: `u < c` gives `LeftHalf`, otherwise `RightHalf`, with `c = start + len / 2`; the two cover the whole free zone;
    3. portrait, `u = y`: `c − H <= u < c + H`, `H = px(HALVES_BAND_HALF)` (Ruling 28), gives `TopHalf` when `u < c`, `BottomHalf` otherwise;
    4. portrait, elsewhere: `u < b_0` gives `FirstThird`, `u < b_1` `MiddleThird`, otherwise `LastThird`; `b_0`, `b_1` unchanged (end of third k + `margin / 2`, which is the owner's page's `floor(m / 2)`).
    - Corners, `Fill`, the two-thirds and `Center` are keyboard-only. Dragging without Ctrl does not change.
    - The test table is the owner's page's 22 points (`owner_test_points`), verbatim.
    - Cost if wrong: the quarters, `Fill` and the two-thirds lose their mouse gesture under Ctrl (the edge drag still gives the quarters and `Fill`; the keyboard gives all of them); bringing a zone back means a step in `drop_zone`, a constant and test points.
28. **The portrait halves band is 240 logical px** (owner): `HALVES_BAND_HALF = 120` logical, ± 180 physical at 150 %, ± 150 at 125 %. It is the only drop-zone constant, in `placement/drop.rs`, and its `///` says it is the owner's to tune. Cost if wrong: one constant and six test points.
29. **The halves band wins over the thirds** (controller). On a small portrait zone the band reaches past `b_0` and `b_1`; the first match wins, so the halves take that ground. The order test of Ruling 25 is replaced by two properties at gaps 0, 10 and 24, on 640 × 480 and 480 × 640 logical px at 100 % and on both real screens: every point of the zone gives `Some(key)`, and lies in that key's frame grown by the margin. Cost if wrong: on a very small portrait zone (480 × 640 at 100 %, any gap) the middle third cannot be reached by mouse; it stays reachable by Ctrl Alt F.
30. **Cancelling a Ctrl drag: release Ctrl, then press Esc** (lead's decision). Esc with Ctrl held is Ctrl+Esc, which may open Start; Berth adds no keyboard hook to prevent it (Ruling 20 holds). The spec says so. Once Ctrl is up the drag is an ordinary edge drag, so the « placement drag: cancelled » log line appears only when an edge zone is active at the Esc (Ruling 22's log needs an active zone). Cost if wrong: a user who presses Esc with Ctrl held may see Start open; the window is still put back.

## Decisions questioned

- **Ctrl Alt E (Ruling 2), resolved by the controller:** AltGr+E is « € » on the owner's AZERTY layout and Windows reports AltGr as Ctrl + right Alt, so E is replaced by R (Ruling 2 rewritten); the bench still checks AltGr+E and AltGr+R.
- **`drop_zone`'s signature (Ruling 17), for the controller:** it takes the margin, one argument more than the sketch, because `b_0` and `b_1` sit on the margin gaps (step 5 of Ruling 16 then, step 4 of Ruling 27 now).
- **Esc with Ctrl held is Ctrl+Esc (Ruling 22), resolved by the lead (Ruling 30):** cancelling a Ctrl drag means releasing Ctrl first, then Esc; no keyboard hook.

## Global Constraints

- Code, identifiers and doc comments in English. Text shown to the user in French, informal, exactly:
  - « Tiers » / « Ctrl Alt D F G »;
  - « Deux tiers » / « Ctrl Alt R T »;
  - « Sur un écran vertical, les tiers s'empilent de haut en bas. »;
  - the taken names: « Ctrl Alt D », « Ctrl Alt F », « Ctrl Alt G », « Ctrl Alt R », « Ctrl Alt T ».
- `berth-core` stays pure: it depends neither on `windows` nor on `tauri`. All `unsafe` code and every Win32 call stay in `crates/berth-shell`; tasks 1 to 6 add none, tasks 7 and 8 add theirs there (`key_state.rs`, `zone_layer.rs`).
- One file, one role; at or under about 300 lines (Ruling 11).
- `#![warn(missing_docs)]`; a `//!` at the head of each module, saying what it does not do; `///` on every public item; TSDoc on every exported TS symbol. A comment says why, never what.
- No settings change (Rulings 8 and 26).
- Text shown to the user for the drop zones, exactly: « Ctrl maintenu pendant le glisser affiche les zones où poser la fenêtre. »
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
6. **The pointer on every band edge of the drop zones, on both screens.**
   - Expected: the place of the owner's 22 points on each side of every edge (Ruling 27); on portrait, the halves band beats the thirds (Ruling 29).
   - Tests: `placement::drop` `owner_test_points` and `every_point_gives_a_place_whose_frame_holds_it` (task 6, amended).
7. **Two places without a chord.**
   - Expected: the thirteen chords keep their indices; a refused chord still names its place; `topHalf` in a snapshot is accepted and named nowhere.
   - Tests: `keys` `two_halves_have_no_chord_and_the_others_keep_their_index`, `snapshotGuards.test.ts` `the top and bottom halves are known place names`, `Windows.test.tsx` `a place without a chord is not named` (task 6).
8. **Ctrl released in the middle of a drag, on the shared edge.**
   - Expected: the zones go, the edge dwell starts from zero.
   - Test: `placement::drag` `releasing_ctrl_restarts_the_dwell` (task 7).
9. **AltGr held during a drag.**
   - Expected: no zones.
   - Test: `key_state` `right_alt_cancels_ctrl` (task 7); bench scenario 10.
10. **The overlay outliving its session or the process.**
    - Expected: gone at the button's release, at Esc, at a lost end, at exit, and with a killed process; never a window region.
    - Tests: `zone_layer` `layer_is_click_through_and_has_no_region` (task 8); bench scenarios 12 to 14.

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
| `crates/berth-core/src/placement/zone.rs` (task 6) | `TopHalf`, `BottomHalf`, `ALL: [PlaceKey; 15]` |
| `crates/berth-core/src/placement/drop.rs` (new), `placement/drop/tests.rs` (new) | `drop_zone`, the bands, `screen_at`, `drop_zone_at` |
| `crates/berth-core/src/placement/cells.rs` (new) | `DropCell`, `drop_cells`, the drawing's cells |
| `crates/berth-core/src/placement/drag.rs` (task 7) | `DragTracker::update_zones` |
| `crates/berth-shell/src/key_state.rs` (new) | `ctrl_held` |
| `crates/berth-shell/src/zone_layer.rs` (new) | `ZoneLayer`, the layered click-through window |
| `apps/berth/src-tauri/src/placement/keys.rs` (task 6) | `chord` returns `Option`, `chorded` |
| `apps/berth/src-tauri/src/placement/drag.rs`, `placement/drag/cursor.rs` (new) | Ctrl in the reading, zones mode, Esc log |
| `apps/berth/src-tauri/src/placement/zones.rs` (new) | the layer's life and its painting |
| `packages/widgets/src/guardBasics.ts`, `barGuards.ts` (new) | split out of `snapshotGuards.ts` |
| `apps/berth/src/views/settings/pages/Windows.tsx` (tasks 6, 9) | `KEYS` with `null`, the Ctrl caption |
| `tools/win-test/bt.ps1` | `down`, `up`, `press`, `release` for a held Ctrl drag |
| spec, ADR 0011, the three READMEs (task 9) | docs of the drop zones |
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

### Task 6: Spatial drop zones and the top and bottom halves, pure

> **Amended after the commit (Rulings 27 to 29).** `drop.rs` now implements the reduced set: the constants `CORNER`, `TOP`, `HALVES` and `TWO_THIRDS` are gone, replaced by `HALVES_BAND_HALF = 120`; `Bands` keeps `c`, `half` (H), `b0`, `b1`. The tests below are history: `drop/tests.rs` holds `bands_in_physical_pixels` (H at 100, 125 and 150 %: 120, 150, 180; `b_0`, `b_1`, `c` as below), `owner_test_points` (the 22 points of `docs/mockups/drag-zones.md`), `every_point_gives_a_place_whose_frame_holds_it` (Ruling 29) and `drop_zone_at_reads_the_pointer_screen`. `landscape_never_gives_a_top_or_bottom_half` and `bands_keep_their_order_on_the_smallest_zone` are dropped.

**Files:**
- Modify: `crates/berth-core/src/placement/zone.rs`:
  - `TopHalf`, `BottomHalf` appended, `ALL: [PlaceKey; 15]` (Ruling 18);
  - two `target_rect` arms; the tests in `zone/tests.rs`.
- Create: `crates/berth-core/src/placement/drop.rs` (`drop_zone`, the bands), with its tests in `crates/berth-core/src/placement/drop/tests.rs` (the test tables are long; both files at or under 300 lines).
- Modify: `crates/berth-core/src/placement/mod.rs` (`mod drop;`, `pub use drop::drop_zone;`, the `//!` names `drop`), `plan.rs` (one test).
- Modify: `apps/berth/src-tauri/src/placement/keys.rs` (`chord` returns `Option<Chord>`, `chorded`), `apps/berth/src-tauri/src/placement.rs` (the « none registered » path uses `keys::chorded()`).
- Modify: `packages/widgets/src/snapshot.ts` (`PlaceKey`, its TSDoc), `snapshotGuards.ts`, `snapshotGuards.test.ts`.
- Create: `packages/widgets/src/guardBasics.ts` (`isRecord`, `isNullableString`, `isNullableBoolean`), `packages/widgets/src/barGuards.ts` (`isBar` and the guards only it uses: tray icon, network, status, output, brightness). `snapshotGuards.ts` is at 300 lines; the split comes first, by a move without change, so the new names fit.
- Modify: `apps/berth/src/views/settings/pages/Windows.tsx`, `Windows.test.tsx` (Ruling 19).

**Interfaces:**
- Consumes: `thirds::span`, `Orientation`, `target_rect`, `free_zone`, `margin_px`.
- Produces:
  - `PlaceKey::TopHalf`, `PlaceKey::BottomHalf`; `target_rect` gives `TopHalf → (left_x, top_y, full_w, half_h)` and `BottomHalf → (left_x, bottom_y, full_w, bottom_h)`, with the names already in `target_rect`;
  - `pub fn drop_zone(cursor: (i32, i32), zone: Rect, margin: i32, orientation: Orientation, dpi_scale: f64) -> Option<PlaceKey>`: Ruling 16, read as Ruling 16 says (half-open bands), with Ruling 17's margin;
  - in `drop.rs`, private: the logical constants `CORNER = 120`, `TOP = 48`, `HALVES = 32`, `TWO_THIRDS = 24`, and `fn px(logical: i32, dpi_scale: f64) -> i32` (`round`);
  - `pub(crate) struct Bands` and `pub(crate) fn bands(zone, margin, orientation, dpi_scale) -> Bands`: the physical edges `drop_zone` compares with (corner and top widths, `c`, `b_0`, `b_1`, H, W). `drop_cells` (task 8) cuts along the same edges;
  - app: `pub fn chord(key: PlaceKey) -> Option<Chord>`; `pub fn chorded() -> Vec<PlaceKey>`; `bindings()` is `PlaceKey::ALL.iter().filter_map(|&k| chord(k))`;
  - TS: `PlaceKey` gains `"topHalf" | "bottomHalf"`; its TSDoc says « most have a shortcut; `topHalf` and `bottomHalf` are reached only by a Ctrl drag on a portrait screen ».

- [ ] **Step 1: Split `snapshotGuards.ts` by a move without change.** Move `isRecord`, `isNullableString` and `isNullableBoolean` to `guardBasics.ts`, and `isTrayIcon`, `isNetwork`, `isStatus`, `isOutput`, `isBrightness`, `isMonitorBrightness`, `isBar` to `barGuards.ts` (exporting `isBar` only, with TSDoc). `pnpm --filter @berth/widgets test`, ESLint and `tsc --noEmit` pass unchanged; `snapshotGuards.ts` is under 220 lines.
- [ ] **Step 2: Write the failing Rust tests.**

```rust
// zone/tests.rs
#[test] fn top_and_bottom_halves_split_the_height() {
    let p = portrait().work;                                  // free zone (-2160, 48, 2160, 3792)
    assert_eq!(target_rect(PlaceKey::TopHalf, p, 15, Orientation::Portrait, p),
               Rect { x: -2145, y: 63, w: 2130, h: 1873 });
    assert_eq!(target_rect(PlaceKey::BottomHalf, p, 15, Orientation::Portrait, p),
               Rect { x: -2145, y: 1951, w: 2130, h: 1874 });
    assert_eq!(target_rect(PlaceKey::TopHalf, Z, 12, Orientation::Landscape, F),
               Rect { x: 12, y: 52, w: 3816, h: 999 });
    assert_eq!(target_rect(PlaceKey::BottomHalf, Z, 12, Orientation::Landscape, F),
               Rect { x: 12, y: 1063, w: 3816, h: 1000 });
}
// halves_ignore_the_orientation gains TopHalf and BottomHalf;
// tiny_zone_never_gives_an_empty_rect already walks PlaceKey::ALL.
#[test] fn the_two_halves_serialize_in_camel_case() {
    // TopHalf → "topHalf", BottomHalf → "bottomHalf"; ALL ends with [.., LastTwoThirds, TopHalf, BottomHalf]
}

// plan.rs
#[test] fn place_frame_gives_the_bottom_half_of_the_portrait_screen() {
    let f = Rect { x: -2000, y: 500, w: 800, h: 600 };
    assert_eq!(place_frame(PlaceKey::BottomHalf, &portrait(), Some(DOCK), 10, f, true),
               Rect { x: -2145, y: 1951, w: 2130, h: 1874 });
}
```

```rust
// drop/tests.rs
const Z: Rect = Rect { x: 0, y: 40, w: 3840, h: 2035 };       // primary free zone, m = 12, 125 %
const P: Rect = Rect { x: -2160, y: 48, w: 2160, h: 3792 };   // portrait free zone, m = 15, 150 %
fn on_primary(x: i32, y: i32) -> Option<PlaceKey> { drop_zone((x, y), Z, 12, Orientation::Landscape, 1.25) }
fn on_portrait(x: i32, y: i32) -> Option<PlaceKey> { drop_zone((x, y), P, 15, Orientation::Portrait, 1.5) }

#[test] fn bands_in_physical_pixels() {
    // (C, T, H, W): 1.0 → (120, 48, 32, 24); 1.25 → (150, 60, 40, 30); 1.5 → (180, 72, 48, 36)
    // b_0, b_1, c: primary (1282, 2558, 1920); portrait (1314, 2573, 1944)
}
#[test] fn primary_test_points() {
    use PlaceKey::*;
    for (x, y, want) in [
        (100, 39, None), (100, 2075, None),
        (0, 40, Some(TopLeft)), (149, 189, Some(TopLeft)), (150, 189, Some(FirstThird)), (149, 190, Some(FirstThird)),
        (3689, 40, Some(Fill)), (3690, 40, Some(TopRight)),
        (0, 1924, Some(FirstThird)), (0, 1925, Some(BottomLeft)), (3839, 2074, Some(BottomRight)),
        (1000, 99, Some(Fill)), (1000, 100, Some(FirstThird)), (1920, 60, Some(Fill)), (1282, 60, Some(Fill)),
        (1251, 1000, Some(FirstThird)), (1252, 1000, Some(FirstTwoThirds)), (1311, 1000, Some(FirstTwoThirds)),
        (1312, 1000, Some(MiddleThird)), (1879, 1000, Some(MiddleThird)),
        (1880, 1000, Some(LeftHalf)), (1919, 1000, Some(LeftHalf)), (1920, 1000, Some(RightHalf)),
        (1959, 1000, Some(RightHalf)), (1960, 1000, Some(MiddleThird)), (1920, 2000, Some(RightHalf)),
        (2527, 1000, Some(MiddleThird)), (2528, 1000, Some(LastTwoThirds)), (2587, 1000, Some(LastTwoThirds)),
        (2588, 1000, Some(LastThird)), (100, 1000, Some(FirstThird)),
    ] { assert_eq!(on_primary(x, y), want, "({x}, {y})"); }
}
#[test] fn portrait_test_points() {
    use PlaceKey::*;
    for (x, y, want) in [
        (-1000, 47, None), (0, 1000, None),
        (-2160, 48, Some(TopLeft)), (-1981, 227, Some(TopLeft)), (-1980, 227, Some(FirstThird)), (-1981, 228, Some(FirstThird)),
        (-181, 48, Some(Fill)), (-180, 48, Some(TopRight)),
        (-2160, 3659, Some(LastThird)), (-2160, 3660, Some(BottomLeft)), (-1, 3839, Some(BottomRight)),
        (-1000, 119, Some(Fill)), (-1000, 120, Some(FirstThird)), (-1000, 1277, Some(FirstThird)),
        (-1000, 1278, Some(FirstTwoThirds)), (-1000, 1349, Some(FirstTwoThirds)), (-1000, 1350, Some(MiddleThird)),
        (-1000, 1895, Some(MiddleThird)), (-1000, 1896, Some(TopHalf)), (-1000, 1943, Some(TopHalf)),
        (-1000, 1944, Some(BottomHalf)), (-1000, 1991, Some(BottomHalf)), (-1000, 1992, Some(MiddleThird)),
        (-1000, 2536, Some(MiddleThird)), (-1000, 2537, Some(LastTwoThirds)), (-1000, 2608, Some(LastTwoThirds)),
        (-1000, 2609, Some(LastThird)), (-2100, 1000, Some(FirstThird)), (-1, 1900, Some(TopHalf)),
    ] { assert_eq!(on_portrait(x, y), want, "({x}, {y})"); }
}
#[test] fn landscape_never_gives_a_top_or_bottom_half() {
    // every 7th point of Z: the key is neither TopHalf nor BottomHalf, and never Center
}
#[test] fn every_point_lies_in_the_frame_it_gives() {
    // Ruling 15. For Z (125 %) and P (150 %), gaps 0, 10 and 24 (m = margin_px(gap, scale)),
    // every 9th point (x, y) of the zone: key = drop_zone(..).unwrap(); the frame
    // target_rect(key, zone, m, orientation, zone) grown by m on each side contains (x, y).
}
#[test] fn bands_keep_their_order_on_the_smallest_zone() {
    // Ruling 25. Scale 1.0, gap 0..=24 (m = gap). Walk u across the zone's middle and keep
    // each run of equal keys once:
    // landscape (0, 0, 640, 480), y = 240, x = 0..640:
    //   [FirstThird, FirstTwoThirds, MiddleThird, LeftHalf, RightHalf, MiddleThird, LastTwoThirds, LastThird]
    // portrait (0, 0, 480, 640), x = 240, y = 0..640:
    //   [Fill, FirstThird, FirstTwoThirds, MiddleThird, TopHalf, BottomHalf, MiddleThird, LastTwoThirds, LastThird]
    // The same two sequences on Z at y = 1000 and on P at x = -1000.
    // So the halves band is inside the middle third, apart from both two-thirds bands.
}
```

```rust
// apps/berth/src-tauri/src/placement/keys.rs
#[test] fn two_halves_have_no_chord_and_the_others_keep_their_index() {
    assert_eq!(chord(PlaceKey::TopHalf), None);
    assert_eq!(chord(PlaceKey::BottomHalf), None);
    let keys: Vec<u16> = bindings().iter().map(|c| c.key).collect();
    assert_eq!(keys, vec![0x25, 0x27, 0x26, 0x28, 0x55, 0x49, 0x4A, 0x4B, 0x44, 0x46, 0x47, 0x52, 0x54]);
    assert_eq!(chorded(), PlaceKey::ALL[..13].to_vec());
}
// every_place_has_its_own_ctrl_alt_chord walks chorded() instead of PlaceKey::ALL.
```

- [ ] **Step 3: Write the failing TS tests.**

```ts
// snapshotGuards.test.ts
test("the top and bottom halves are known place names", () => {
  expect(isSnapshot({ ...fixture, windows: { taken: ["topHalf", "bottomHalf"] } })).toBe(true);
  expect(isSnapshot({ ...fixture, windows: { taken: ["leftThird"] } })).toBe(false);
});

// Windows.test.tsx
test("a place without a chord is not named", () => {
  render(<Windows settings={settingsWith()} windows={{ taken: ["topHalf"] }} />);
  expect(screen.queryByText(/Déjà utilisés/)).toBeNull();
  render(<Windows settings={settingsWith()} windows={{ taken: ["bottomHalf", "firstThird"] }} />);
  expect(screen.getByText("Déjà utilisés par une autre application : Ctrl Alt D.")).toBeTruthy();
});
```

- [ ] **Step 4: Run them to see them fail.**
  - `tools/win/berth-win cargo test -p berth-core placement`: FAIL, the variants and `drop_zone` are missing.
  - `tools/win/berth-win cargo test -p berth placement::keys`: FAIL.
  - `pnpm --filter @berth/widgets test` and `pnpm --filter @berth/app test -- Windows`: FAIL.
- [ ] **Step 5: Implement.**
  - `drop_zone` works on `(u, v)` like `thirds::span`: map the cursor and the zone to the split axis once, then run Ruling 16's six steps in order. Read `b_0` and `b_1` from `span(zone, margin, orientation, k, 1)`: `b_k` is the end of third k along `u` plus `margin / 2`.
  - The `//!` of `drop.rs` says: which place a pointer gives while Ctrl is held; it does not read the keyboard, choose a screen (task 7) or draw (task 8).
  - The two variants' `///`: « Top half of the zone, given by a Ctrl drag on a portrait screen; no chord. » and « Bottom half … ».
  - `Windows.tsx`: `KEYS` as Ruling 19, `const named = windows.taken.flatMap((key) => KEYS[key] ?? [])`, and the line shows when `named.length > 0`.
- [ ] **Step 6: Run them to see them pass**, then `tools/check.sh`.
- [ ] **Step 7: Commit.** `feat(core): spatial drop zones and the top and bottom halves`

---

### Task 7: Ctrl during a drag picks a drop zone

**Files:**
- Create: `crates/berth-shell/src/key_state.rs` (`ctrl_held`), re-exported from `lib.rs`.
- Modify: `crates/berth-core/src/placement/drop.rs` (`screen_at`, `drop_zone_at`, with tests in `drop/tests.rs`), `crates/berth-core/src/placement/drag.rs` (`update_zones`), `mod.rs` (re-exports).
- Modify: `apps/berth/src-tauri/src/placement/drag.rs` (262 lines). First, by a move without change, `follow_cursor` goes to a new `placement/drag/cursor.rs`; then the reading carries Ctrl.

**Interfaces:**
- Consumes: `drop_zone`, `free_zone`, `margin_px`, `Orientation`, `DragZone` (tasks 3 and 6); the `placement-drag` thread of lot 6.
- Produces:
  - `berth_shell::ctrl_held() -> bool`: `GetAsyncKeyState(VK_CONTROL)` down and `GetAsyncKeyState(VK_RMENU)` up (Ruling 20), through a pure `fn ctrl_from(ctrl: bool, right_alt: bool) -> bool`. Source: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getasynckeystate>; AltGr as Ctrl + right Alt: <https://learn.microsoft.com/windows/win32/inputdev/about-keyboard-input>.
  - `pub fn screen_at(cursor: (i32, i32), monitors: &[MonitorInfo]) -> Option<usize>`: the first screen whose bounds contain the cursor.
  - `pub fn drop_zone_at(cursor: (i32, i32), monitors: &[MonitorInfo], dock: Option<Rect>, gap: u16) -> Option<DragZone>`: `drop_zone` on that screen's `free_zone`, with `margin_px(gap, scale)` and `Orientation::of(bounds)`; `shared_edge` is always `false` (Ruling 21).
  - `DragTracker::update_zones(&mut self, cursor, frame, monitors, dock, gap) -> Option<DragZone>`: `None` once the loop is a resize (same rule as `update`); otherwise forgets the edge candidate and returns `drop_zone_at`.
  - App: `struct Reading { cursor: (i32, i32), held: bool, ctrl: bool }`, posted by the cursor thread; `Session` gains `ctrl: bool`. `moved` calls `update_zones` when `ctrl`, `update` otherwise, and redraws when the zone or `ctrl` changed.

- [ ] **Step 1: Move `follow_cursor` to `placement/drag/cursor.rs` without change.** `tools/win/berth-win cargo test -p berth placement` passes as before; both files at or under 300 lines.
- [ ] **Step 2: Write the failing tests.**

```rust
// berth-shell key_state.rs
#[test] fn right_alt_cancels_ctrl() {
    assert!(ctrl_from(true, false));
    assert!(!ctrl_from(true, true));     // AltGr
    assert!(!ctrl_from(false, false));
    assert!(!ctrl_from(false, true));
}

// berth-core drop/tests.rs (ms() = [primary(), portrait()])
#[test] fn drop_zone_at_reads_the_pointer_screen() {
    let at = |c| drop_zone_at(c, &ms(), Some(DOCK), 10).map(|z| (z.monitor, z.key, z.shared_edge));
    assert_eq!(at((1920, 1000)), Some((0, PlaceKey::RightHalf, false)));
    assert_eq!(at((-1000, 1944)), Some((1, PlaceKey::BottomHalf, false)));
    assert_eq!(at((-1, 1900)), Some((1, PlaceKey::TopHalf, false)));   // shared edge, no dwell
    assert_eq!(at((100, 2100)), None);                                  // dock strip
    assert_eq!(at((5000, 100)), None);                                  // no screen
    assert_eq!(screen_at((-1, 0), &ms()), Some(1));
    assert_eq!(screen_at((0, 0), &ms()), Some(0));
}

// berth-core drag.rs
#[test] fn ctrl_zones_act_at_once_on_a_shared_edge() {
    let mut t = DragTracker::new(F);
    let z = t.update_zones((-3, 1900), F_MOVED, &ms(), Some(DOCK), 10).unwrap();
    assert_eq!((z.monitor, z.key, z.shared_edge), (1, PlaceKey::TopHalf, false));
}
#[test] fn releasing_ctrl_restarts_the_dwell() {
    let mut t = DragTracker::new(F);
    assert_eq!(key(&mut t, (-3, 1900), 0), None);                  // edge, waiting
    assert!(t.update_zones((-3, 1900), F_MOVED, &ms(), Some(DOCK), 10).is_some()); // Ctrl down
    assert_eq!(key(&mut t, (-3, 1900), 450), None);                // Ctrl up: the wait starts again
    assert_eq!(key(&mut t, (-3, 1900), 850), Some(PlaceKey::MiddleThird));
}
#[test] fn a_resize_offers_no_drop_zone() {
    let mut t = DragTracker::new(F);
    let wider = Rect { w: 900, ..F };
    assert_eq!(t.update_zones((1000, 1000), wider, &ms(), Some(DOCK), 10), None);
    assert_eq!(t.update_zones((1000, 1000), F_MOVED, &ms(), Some(DOCK), 10), None); // for good
}
```

```rust
// apps/berth/src-tauri/src/placement/drag.rs: Esc, as Windows reports it (Ruling 22)
#[test] fn a_drop_zone_released_where_the_drag_began_places_nothing() {
    assert_eq!(on_drop(Some(PlaceKey::TopHalf), false, F, F), None);
    assert_eq!(on_drop(Some(PlaceKey::TopHalf), false, F, F_MOVED), Some(PlaceKey::TopHalf));
}
```

- [ ] **Step 3: Run them to see them fail.** `tools/win/berth-win cargo test -p berth-shell key_state`, `-p berth-core placement`, `-p berth placement::drag`. Expected: FAIL, the functions are missing (the `on_drop` test passes already: it pins Ruling 22).
- [ ] **Step 4: Implement.**
  - `key_state.rs`'s `//!`: reads the state of keys now; it hooks nothing and never takes a keystroke away from anyone (Ruling 20). The `unsafe` block carries its `SAFETY` line, as `drag.rs`'s `button_down` does.
  - The cursor thread reads `berth_shell::ctrl_held()` beside the cursor and the button, and posts one `Reading`.
  - `close`: when `cancelled` holds and a zone was active, log « placement drag: cancelled, nothing placed ». Berth reads no Esc (Ruling 22).
  - The preview needs no change: a zone from `update_zones` goes through `place_frame` as any other.
  - The drag module's `//!` gains: « Ctrl held turns the edges off and the drop zones on (`update_zones`); its release gives the edges back. »
- [ ] **Step 5: Run them to see them pass**, then `tools/check.sh`.
- [ ] **Step 6: Commit.** `feat(placement): Ctrl during a drag picks a drop zone`

---

### Task 8: The zones drawn on the pointer's screen

**Files:**
- Create: `crates/berth-core/src/placement/cells.rs` (`DropCell`, `drop_cells`, tests in-module); modify `mod.rs`.
- Create: `crates/berth-shell/src/zone_layer.rs` (`ZoneLayer`), re-exported from `lib.rs`.
- Create: `apps/berth/src-tauri/src/placement/zones.rs` (the layer's life on the main thread, and `paint`).
- Modify: `apps/berth/src-tauri/src/placement/drag.rs` (show, hide and close the zones; the plate goes below the layer), `placement/preview.rs` (nothing but its `//!`, which names the layer above it).

**Interfaces:**
- Consumes: `bands` (`c`, `half`, `b0`, `b1`) and `drop_zone` (task 6, as amended by Ruling 27), `screen_at` (task 7), `Plate` and the preview (lot 6).
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct DropCell { pub rect: Rect, pub key: PlaceKey, pub top: bool, pub right: bool, pub bottom: bool, pub left: bool }`: a rectangle of the free zone where `drop_zone` gives `key` everywhere; a side is `true` when it borders another place or the zone's edge (a side to stroke).
  - `pub fn drop_cells(zone: Rect, margin: i32, orientation: Orientation, dpi_scale: f64) -> Vec<DropCell>`: the zone cut along the split axis only (Ruling 24 as amended): landscape at `c`, two cells; portrait at `b_0`, `c − H`, `c`, `c + H`, `b_1`, sorted, deduplicated and kept only strictly inside the zone (on a small zone the halves band passes `b_0` and `b_1`, Ruling 29), six cells on the owner's portrait screen. Each cell spans the zone across the axis and is keyed by `drop_zone` at its top-left pixel. Sides across the axis are always `true` (the zone's edge); a side along the axis is `true` when the neighbour has another key or is the zone's edge.
  - `berth_shell::ZoneLayer` (main thread only, not `Send`):
    - `pub fn open() -> io::Result<ZoneLayer>`: a hidden, unowned `WS_POPUP` window, extended styles `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`, title `"Berth zones"` for the bench;
    - `pub fn handle(&self) -> WindowHandle`;
    - `pub fn show_below(&self, rect: (i32, i32, i32, i32), pixels: &[u32], above: WindowHandle) -> io::Result<()>`: copies `pixels` (premultiplied BGRA, top-down rows, `w × h`) into a 32-bit DIB section, `UpdateLayeredWindow` with `ULW_ALPHA` at `rect`, then `SetWindowPos` just under `above`, `SWP_NOACTIVATE | SWP_SHOWWINDOW`. `# Errors` when `pixels.len() != w × h` or Windows refuses;
    - `Drop` destroys the window. Never `SetWindowRgn` (CLAUDE.md rule 9).
    - Sources: <https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-updatelayeredwindow>, <https://learn.microsoft.com/windows/win32/winmsg/extended-window-styles>, <https://learn.microsoft.com/windows/win32/api/wingdi/nf-wingdi-createdibsection>.
  - App `zones.rs`:
    - `pub fn paint(cells: &[DropCell], zone: Rect, hovered: Option<PlaceKey>, dpi_scale: f64) -> Vec<u32>`: transparent everywhere; each `true` side stroked `round(2 × scale)` px inside its own cell with `OUTLINE = 0xB3B3_B3B3` (white, 70 %, premultiplied); the hovered key's cells filled with `FILL = 0x2626_2626` (white, 15 %) under their strokes;
    - `pub fn show(monitor: &MonitorInfo, index: usize, dock: Option<Rect>, gap: u16, hovered: Option<PlaceKey>, above: WindowHandle) -> Option<WindowHandle>`: opens the layer once per session, paints again only when `(index, hovered)` changed, returns the layer's handle so the plate goes below it;
    - `pub fn hide()` (Ctrl up), `pub fn close()` (session end, a lost end, `drag::stop`).

- [ ] **Step 1: Write the failing tests.**

```rust
// berth-core cells.rs
const Z: Rect = Rect { x: 0, y: 40, w: 3840, h: 2035 };
const P: Rect = Rect { x: -2160, y: 48, w: 2160, h: 3792 };
fn screens() -> [(Rect, i32, Orientation, f64); 2] {
    [(Z, 12, Orientation::Landscape, 1.25), (P, 15, Orientation::Portrait, 1.5)]
}
#[test] fn cells_tile_the_zone() {
    // for each screen: every cell inside the zone, no two overlap, areas sum to zone.w × zone.h
}
#[test] fn each_cell_is_one_place() {
    // for each cell and each of its four corner pixels (x, y), (x + w − 1, y), (x, y + h − 1),
    // (x + w − 1, y + h − 1): drop_zone(..) == Some(cell.key)
}
#[test] fn cells_follow_the_bands() {
    use PlaceKey::*;
    let land = drop_cells(Z, 12, Orientation::Landscape, 1.25);
    assert_eq!(land.iter().map(|c| (c.rect, c.key)).collect::<Vec<_>>(), vec![
        (Rect { x: 0, y: 40, w: 1920, h: 2035 }, PlaceKey::LeftHalf),
        (Rect { x: 1920, y: 40, w: 1920, h: 2035 }, PlaceKey::RightHalf),
    ]);
    let port = drop_cells(P, 15, Orientation::Portrait, 1.5);
    let cuts: Vec<(i32, PlaceKey)> = port.iter().map(|c| (c.rect.y, c.key)).collect();
    assert_eq!(cuts, vec![(48, FirstThird), (1314, MiddleThird), (1764, TopHalf),
                          (1944, BottomHalf), (2124, MiddleThird), (2573, LastThird)]);
}
#[test] fn strokes_mark_where_the_place_changes() {
    let cells = drop_cells(Z, 12, Orientation::Landscape, 1.25);
    let at = |x, y| *cells.iter().find(|c| contains(c.rect, (x, y))).unwrap();
    let left = at(0, 40);
    assert_eq!((left.key, left.top, left.right, left.bottom, left.left), (PlaceKey::LeftHalf, true, true, true, true));
    let cells = drop_cells(P, 15, Orientation::Portrait, 1.5);
    let at = |x, y| *cells.iter().find(|c| contains(c.rect, (x, y))).unwrap();
    assert!(at(-1000, 1943).bottom);                  // top half against bottom half
    assert!(at(-1000, 1500).top && at(-1000, 1500).bottom); // middle third between first third and top half
}
#[test] fn small_portrait_zone_has_no_middle_third_cell() {
    // Ruling 29: on (0, 0, 480, 640) at 100 %, gap 0, 10 and 24, the halves band covers b_0 and b_1:
    // the keys are [FirstThird, TopHalf, BottomHalf, LastThird], and the cells still tile the zone.
}
```

```rust
// berth-shell zone_layer.rs (runs on Windows)
#[test] fn layer_is_click_through_and_has_no_region() {
    let layer = ZoneLayer::open().expect("layer opens");
    // GetWindowLongPtrW(GWL_EXSTYLE) holds WS_EX_LAYERED, WS_EX_TRANSPARENT, WS_EX_NOACTIVATE
    // and WS_EX_TOOLWINDOW; GetWindowRgn gives ERROR (no region); the window is not visible.
    assert!(layer.show_below((0, 0, 4, 2), &[0; 8], WindowHandle(0)).is_ok());
    assert!(layer.show_below((0, 0, 4, 2), &[0; 7], WindowHandle(0)).is_err());
    let hwnd = layer.handle();
    drop(layer);
    // IsWindow(hwnd) is false
}

// apps/berth/src-tauri/src/placement/zones.rs
#[test] fn paint_strokes_the_borders_and_fills_the_hovered_place() {
    let z = Rect { x: 0, y: 40, w: 3840, h: 2035 };
    let cells = drop_cells(z, 12, Orientation::Landscape, 1.25);
    let px = paint(&cells, z, Some(PlaceKey::LeftHalf), 1.25);
    let at = |x: i32, y: i32| px[((y - z.y) * z.w + (x - z.x)) as usize];
    assert_eq!(px.len(), 3840 * 2035);
    assert_eq!(at(1919, 1000), OUTLINE);   // stroke, 3 px inside the left half
    assert_eq!(at(1916, 1000), FILL);      // past the stroke, inside the hovered left half
    assert_eq!(at(1920, 1000), OUTLINE);   // stroke, 3 px inside the right half
    assert_eq!(at(1923, 1000), 0);         // past the stroke, not hovered
    assert_eq!(at(0, 1000), OUTLINE);      // the zone's edge
    assert_eq!(at(1000, 1000), FILL);      // inside the hovered left half
}
```

- [ ] **Step 2: Run them to see them fail.** `tools/win/berth-win cargo test -p berth-core placement::cells`, `-p berth-shell zone_layer`, `-p berth placement::zones`. Expected: FAIL, nothing exists yet.
- [ ] **Step 3: Implement `drop_cells`, `ZoneLayer` and `paint`.** `cells.rs`'s `//!`: cuts the free zone into cells for drawing; it neither draws nor picks a place for the pointer (that is `drop`). `zone_layer.rs`'s `//!`: a click-through layered window showing pixels it is given; it draws nothing itself, decides no place and never takes a region.
- [ ] **Step 4: Wire it in the drag session.**
  - When a reading has `ctrl`: `screen_at` gives the screen; `zones::show(...)` returns the layer; `preview::show(app, at, layer)` puts the plate below it. Without a screen (pointer off every screen), the layer hides.
  - When `ctrl` goes from `true` to `false`: `zones::hide()`, and the preview goes back to the dragged window as `above`.
  - `close`, the lost-end path of `moved`, `open` replacing an older session and `stop` call `zones::close()`.
  - Opening, painting and hiding run outside the session's borrow, as the preview does today (they run window procedures).
- [ ] **Step 5: Run them to see them pass**, then `tools/check.sh`. Check `drag.rs`, `zones.rs`, `zone_layer.rs` and `cells.rs` are at or under 300 lines.
- [ ] **Step 6: Commit.** `feat(placement): drop zones drawn on the pointer's screen`

---

### Task 9: Docs and bench scenarios of the drop zones

**Files:**
- Modify: `docs/superpowers/specs/2026-12-06-berth-shell-design.md`:
  - « Fenêtres », mouse bullet, add: « Ctrl maintenu pendant le glisser affiche des zones de dépôt sur l'écran du pointeur : chaque zone est dessinée là où la fenêtre atterrira, et la survoler montre sa place exacte, marge comprise. Sur un écran horizontal, les zones sont les deux moitiés ; sur un écran vertical, les trois tiers, et les moitiés haute et basse dans une bande de 240 px autour du milieu. Les coins, « Remplir » et les deux tiers restent au clavier. Relâcher le bouton dans une zone y pose la fenêtre ; relâcher Ctrl rend le glisser normal. Pour annuler, relâcher Ctrl, puis appuyer sur Échap : Ctrl+Échap peut ouvrir le menu Démarrer. Maquette : `docs/mockups/drag-zones.md`. »
  - Lots table, row 6 bis: « Tiers pour les écrans verticaux, zones de dépôt sous Ctrl ».
- Modify: `docs/adr/0011-window-placement.md`:
  - a new « ### Drop zones under Ctrl (lot 6 bis) » under Decision: Rulings 15, 17 to 24 as amended, and 26 to 30 (the reduced set, the owner's words, `HALVES_BAND_HALF = 120` with ± 150 at 125 % and ± 180 at 150 %, the halves band winning over the thirds, cancelling by releasing Ctrl then Esc), the overlay choice (Ruling 23) and why not a webview; Rulings 16 and 25 named as superseded in one line;
  - « What is placed »: `TopHalf` and `BottomHalf`, without a chord;
  - « Limits »: no labels in the zones; corners, `Fill` and the two-thirds have no Ctrl drop zone (Ruling 27); Ctrl+Esc may open Start, so a Ctrl drag is cancelled by releasing Ctrl then Esc, with no hook (Ruling 30); AltGr never shows the zones; on a small portrait zone (480 × 640 logical px at 100 %) the middle third has no drop zone, Ctrl Alt F still reaches it (Ruling 29); a drag that ends on its start frame is a cancel;
  - « To measure on the bench »: scenarios 21 to 26 below.
- Modify: `crates/berth-core/README.md` (`drop_zone`: the reduced set, halves on landscape, thirds and halves on portrait; `drop_zone_at`, `screen_at`, `drop_cells`, the two halves), `crates/berth-shell/README.md` (`ctrl_held`, `ZoneLayer`), `apps/berth/README.md` (placement: Ctrl drop zones, `placement/zones.rs`).
- Modify: `apps/berth/src/views/settings/pages/Windows.tsx`, `Windows.test.tsx` (Ruling 26).
- Modify: `tools/win-test/bt.ps1` (four commands for a held Ctrl drag). `CLAUDE.md`'s list of bench commands is the owner's: `docs/recette/lot-6b.md` lists the new ones instead.

**Interfaces:**
- Consumes: tasks 6 to 8.
- Produces:
  - `bt down <vk>` and `bt up <vk>`: one key pressed, or released (`keybd_event`, hexadecimal code, as `key`);
  - `bt press x y` and `bt release`: the primary button down at a point, and up where the pointer is; `bt move` already moves the pointer between them.

- [ ] **Step 1: Write the failing view test.**

```tsx
// Windows.test.tsx
test("the Ctrl drop zones are told", () => {
  render(<Windows settings={settingsWith()} windows={{ taken: [] }} />);
  expect(screen.getByText("Ctrl maintenu pendant le glisser affiche les zones où poser la fenêtre.")).toBeTruthy();
});
```

- [ ] **Step 2: Run it to see it fail**, then add the caption under « Glisser une fenêtre vers un bord ou un coin la place aussi. », and run it to see it pass.
- [ ] **Step 3: Write the docs and the four `bt` commands.** In `bt.ps1`, comments in French like the others: `down`/`up` « touche enfoncée / relâchée, code hexa », `press`/`release` « bouton principal enfoncé en x y / relâché ».
- [ ] **Step 4: Check them.** `tools/win/berth-win cargo doc -p berth-core -p berth-shell --no-deps` with no warning, the TypeDoc build, and `tools/check.sh`.
- [ ] **Step 5: Commit.** `docs: drop zones in the spec, ADR 0011, the READMEs and the bench tool`

ADR scenarios to add (the bench runs them in task 5, scenarios 10 to 15):
21. Ctrl drag on the primary: the layer covers `(0, 40, 3840, 2035)`, click-through, with one stroke at x = 1920; the left half's points give `(12, 52, 1902, 2011)` and the right half's `(1926, 52, 1902, 2011)`, corners and top included; release at (1000, 1000): `(12, 52, 1902, 2011)`. AltGr held instead of Ctrl: no layer.
22. The same on the portrait screen, one point per zone: the three thirds `(-2145, 63, 2130, 1244)`, `(-2145, 1322, 2130, 1244)` (both pieces), `(-2145, 2581, 2130, 1244)`, and the halves band from y = 1764 to 2124; release at `(-1000, 1850)`: `TopHalf (-2145, 63, 2130, 1873)`; at `(-1000, 2050)`: `BottomHalf (-2145, 1951, 2130, 1874)`.
23. Ctrl released before the button: the layer goes; the right edge of the primary then gives the half as in scenario 7; on the shared edge, the dwell starts again.
24. Cancelling a Ctrl drag as the spec says: Ctrl released, then Esc: the window back where it was, nothing placed, the layer gone; « cancelled » in the log when an edge zone was active at the Esc (Ruling 30). Esc with Ctrl held (Ctrl+Esc): what opened, if anything, is recorded.
25. Debug process killed during a Ctrl drag: the layer and the plate go with it; snapping and the native taskbar come back through the guard.
26. A Ctrl drag of an Explorer window to a third: placed, and nothing else happens (no file copied or selected, no other window, no menu).

---

### Task 5: Bench run on Windows (runs last, after task 9)

This task keeps its number, which the Rulings and the ADR cite, but runs after task 9 and covers the drop zones too (scenarios 10 to 15, ADR 0011 scenarios 21 to 26).

**Files:**
- Create: `docs/recette/lot-6b.md`, `docs/recette/captures/lot-6b/l6b-*.png`
- Modify: `docs/adr/0011-window-placement.md` (« Bench results » for scenarios 16 to 26)

**Preparation** (lot 6's, shortened):
- Ask Nova for a slot, and warn the owner that the mouse and keyboard will move on their own. Scenarios 10 to 15 hold Ctrl down through `bt down 11`: say so too.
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
10. Ctrl drag on the primary (`bt press` on the test window's title bar, `bt move` to (1000, 1000), `bt down 11`):
    - `bt wins` shows « Berth zones » on `(0, 40, 3840, 2035)`, with its extended styles; capture it once;
    - `bt move` to each point, and read the plate's rectangle each time: (1000, 1000), (1919, 1000), (0, 40) and (100, 2000) give the left half `(12, 52, 1902, 2011)`; (1920, 1000), (3000, 1000), (1920, 60) and (3839, 2074) give the right half `(1926, 52, 1902, 2011)` (no corner, no `Fill`, no two-thirds: Ruling 27);
    - `bt release` at (1000, 1000): the window's frame is `(12, 52, 1902, 2011)`; then `bt up 11`;
    - AltGr instead of Ctrl (`bt down A5`, `bt down 11`): no layer; release both.
11. The same on the portrait screen, at one point of each zone and on both sides of every band edge of the mockup's table:
    - (-2160, 48), (-1000, 900) and (-1000, 1313): the top third `(-2145, 63, 2130, 1244)`;
    - (-1000, 1314), (-1000, 1763), (-1000, 2124) and (-1000, 2572): the middle third `(-2145, 1322, 2130, 1244)`;
    - (-1000, 1764) and (-1000, 1943): the top half `(-2145, 63, 2130, 1873)`;
    - (-1000, 1944) and (-1000, 2123): the bottom half `(-2145, 1951, 2130, 1874)`;
    - (-1000, 2573) and (-1, 3839): the bottom third `(-2145, 2581, 2130, 1244)`;
    - release at (-1000, 1850): `(-2145, 63, 2130, 1873)`; again, release at (-1000, 2050): `(-2145, 1951, 2130, 1874)`.
12. Ctrl released first: zones shown over (1920, 1000), `bt up 11`: the layer is gone; `bt move` to (3836, 1000): the edge preview, the half; release: `(1926, 52, 1902, 2011)`. Then the same at the shared edge (x = −3, y = 1900) with Ctrl released there: nothing for 400 ms, then the middle third.
13. Cancel as the spec says (Ruling 30):
    - zones shown over (1000, 1000), `bt up 11` (the layer goes), `bt key 1B`: the window is back on its start frame, nothing placed; no log line, since no edge zone is active there. Then `bt release`.
    - Again, but `bt move` to (3836, 1000) after `bt up 11` (the edge half is active), then `bt key 1B`: back on its start frame, nothing placed, « placement drag: cancelled » in the log. Then `bt release`.
    - Once, `bt key 1B` with Ctrl still down (Ctrl+Esc): the window back, nothing placed, the layer gone. Record what opened, if anything (Start, Berth's or Windows'), and close it. Then `bt release`, `bt up 11`.
14. Crash: zones shown, the debug process killed by its pid: no window of that pid remains (`bt wins`), the dragged window stays usable, snapping and the native taskbar come back through the guard. Then `bt release`, `bt up 11`, and `tools/win/berth-win run` again for what follows.
15. Explorer: a window opened by the bench (`explorer.exe` on `%TEMP%\berth-trial\test`, its hwnd noted: the pid is the shell's, so the guard checks the hwnd), Ctrl drag to (1000, 1000), release: placed in the left half `(12, 52, 1902, 2011)` (Ruling 27); no file copied, moved or selected, no other window or menu opened. Close it.

After every scenario from 10 on, whatever happened: `bt release` and `bt up 11` (and `bt up A5` after AltGr). A Ctrl left down would turn the owner's next keys into shortcuts.

- [ ] **Step 1: Run the scenarios and capture.** Crop the captures so they show none of the owner's data.
- [ ] **Step 2: Put everything back.**
  - `tools/win/berth-win stop`, then the debug `berth.exe --restore`.
  - The debug settings have the same sha256.
  - `SPI_GETWINARRANGING` and `bt mon` are as read before.
  - Close the test windows, Explorer's included; Ctrl and AltGr are up (`bt up 11`, `bt up A5`).
  - Tell Nova « banc libre ».
- [ ] **Step 3: Write `docs/recette/lot-6b.md`.** Say what was measured and what was not. Report the results in ADR 0011's « Bench results ».
- [ ] **Step 4: Commit.** `docs: lot 6 bis acceptance run`
