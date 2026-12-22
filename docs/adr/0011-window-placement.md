# 0011 — Window placement

Status: written (lot 6, task 10; thirds added in lot 6 bis); measured at the acceptance run (task 11, `docs/recette/lot-6.md`) except the bench fixes (tasks 12 and 13) and the keyboard hook, which are checked on the installed build after the merge.

## Context

The owner asked Berth to place the window in front: halves, quarters, fill and centre, with an adjustable margin around and between windows, inside the free space between the top bar and the dock. The keyboard does it with Ctrl Alt + arrows and U I J K. A « Fenêtres » settings page holds the margin (spec, « Fenêtres »).

On 2026-12-07 the owner settled two more points:

1. **Mouse placement.** Dragging a window by its title bar to the left or right edge gives a half, to a corner a quarter, to the top edge fills. A preview shows the place before the drop, with the keyboard's margin. This replaces Windows' snapping while Berth runs, and Windows gets it back when Berth stops, even after a crash.
2. **A maximized window has no margin.** It goes from under the bar to the bottom of the screen. The dock takes no room from it: it stops reserving its strip, hides while the window in front of its screen is maximized, and comes back when the pointer touches the bottom of the screen or when no maximized window is in front any more.

Two things in place before this lot stood in the way:

- **Windows' snapping** (`SPI_GETWINARRANGING`) shows its own preview and its snap layouts on the same gestures, and owns Win+arrows. Two snapping systems on one drag would fight.
- **The dock was an app bar of the bottom edge** (ADR 0007). It reserved a full-width strip, so a maximized window stopped above it. That is what the second decision undoes.

## Decision

### Free zone and margin

- **The free zone is computed in memory, not read from Windows** (Ruling 1). It is the work area, minus the dock's strip (`dock_reserve`) on the dock's screen (`berth_core::placement::free_zone`). Since the dock reserves nothing, the work area runs from under the bar to the bottom of the screen; another application's bottom app bar still shrinks it, and so is still respected.
- The zone stops above the dock **while the dock exists, even hidden**, at its real size (`dock_reserve` at the current `dock_pct`) (Ruling 17). Without a dock it is the work area.
- **The widget tiles use the same zone** (`layout::grid_of(monitor, widget_pct, dock)`), so no row of tiles sits under the dock.
- **Margin** in physical pixels: `floor(gap × scale)` (`margin_px`). The prototype measured 12 px for 10 at 125 %, 15 at 150 %. The setting `windowGap` goes from 0 to 24, 10 by default (settings schema 5).

### What is placed

- **Maximized windows** (Ruling 7) are restored first (`ShowWindowAsync(SW_RESTORE)`), then placed with `SetWindowPos(SWP_ASYNCWINDOWPOS)`. Both go to the window's own thread queue, so a hung application never blocks Berth. A maximized window's invisible borders are not its restored ones (at the bench, 125 %: 9 px on every side maximized, 8/0/8/8 restored), and the restored ones cannot be read before the restore. So a shortcut or the application menu restores the window, polls every 10 ms, for 300 ms at most, until it is no longer maximized and has moved, then reads its geometry again and places it (`berth_shell::restore_and_wait`; on the hotkey thread, the Win+← → thread or a blocking task, never the main thread). A window still maximized after the bound is placed with its maximized borders, as before, with a log line. The drag, on the main thread, never waits.
- **Never placed** (Ruling 8), by keyboard or mouse, in one predicate (`berth_shell::placeable`):
  - Berth's own windows, except the settings window (2026-12-22, see « Settings window » below);
  - the shell's (desktop, taskbars);
  - a minimized, invisible or cloaked window;
  - a fullscreen window;
  - a window without a full system title bar (`WS_CAPTION`).
- **Centre** (Ruling 5) keeps the size of the visible frame, reduced if needed to the free zone minus two margins, and puts the window in the middle of the free zone.
- **Window that cannot be resized** (no `WS_THICKFRAME`, Ruling 6): it keeps its size and is centred in the place, bounded by the free zone.
- **Which screen** (Ruling 9): the one holding most of the visible frame, else the primary. A key never moves a window to another screen.

### Keyboard

- **Chords** (Ruling 15; reworked for issue #67, 2026-12-16): the Ctrl Alt chords go through the low-level keyboard hook, not `RegisterHotKey`. The hook sees the sided keys: AltGr is a left Ctrl plus the **right** Alt (`VK_RMENU`), a chord is Ctrl plus the **left** Alt (`VK_LMENU`), with neither Shift nor Win and not injected. A press of a bound key under those modifiers is swallowed and placed once; a held key's repeats place nothing more; every swallowed key keeps its own release (rollover), and a key whose release was lost is forgotten once Ctrl or the left Alt were seen let go, so it never eats a later chord (`placement::chords`, pure and tested; `placement::decide` orders it after the Win+arrows). The hook is installed in every case, not only with Windows' snapping off; the Win+arrows join it only then. After a swallowed chord, the left Alt's release gets the neutral key `0xE8` first, as Win's does, so the application in front does not open its menu bar. There is no switch to turn the chords off: the mockup has none. The « Fenêtres » page says that the right Alt (AltGr) is never taken. Replaces the first design, one `HotkeySet` registered with `RegisterHotKey` (`MOD_CONTROL | MOD_ALT | MOD_NOREPEAT`) with a `taken` list in the snapshot and a caption naming the chords another application held; both are gone, and so is `HotkeySet`.
  - **AltGr types again** (issue #8, then #67). `RegisterHotKey` reported AltGr+D as Ctrl Alt D (bench, 2026-12-09, Belgian AZERTY: AltGr on D, F, G, R, Y, U, I, J and K placed the window), and the fix of #8 only cancelled the placement while taking the keystroke, so the AltGr character was lost on layouts that have one on a chord key (Hungarian, Czech, Croatian: AltGr+F and AltGr+G type « [ » and « ] »; US-International: AltGr+R, D, Y, U and I; from the layouts' published maps, see #67). The hook passes AltGr whole. On a layout without AltGr, Ctrl with the right Alt no longer places.
  - **Cost**: a low-level hook sees every keystroke of the session; its callback only decides and hands off, and Windows removes a hook that answers too slowly (`LowLevelHooksTimeout`). Another application's own Ctrl Alt hotkey registered with `RegisterHotKey` no longer conflicts: the hook comes first and the chord is Berth's. Not measured on the bench yet.
- **Win+↑ and Win+↓ joined the hook, and every Win+arrow may change screen** (owner, 2026-12-11; this replaces « Win+↑ and Win+↓ are left to Windows » and « A key never moves a window to another screen » for the Win+arrows; the Ctrl Alt chords are unchanged). `berth_core::placement::step` decides, from the window read before any restore: ← gives the left half, → the right half, ↑ fills, ↓ centres, on the window's own screen. A window already in that place (its visible frame and the place overlap at 90 % or more, intersection over union, so that an application rounding its size to a text cell still counts; a maximized window counts as filled for ↑ and as in no other place) goes to the screen beyond that edge: the screens lying wholly past it, the one sharing the most of the edge, then the closest. There, ← enters the right half, → the left half, ↑ fills, ↓ centres, so repeated presses walk across the screens as Windows' own Win+← → do. Without a screen that way, the window takes its place again and stays. The move runs `place`'s path with the screen named (`step_press`). Cost: Win+↑ no longer maximizes and Win+↓ no longer minimizes while Berth runs; Win+Shift+arrows stay Windows'.
- **Win+← and Win+→ go through a low-level keyboard hook** (Ruling 18, asked by the owner; task 13 replaces the first design, which registered the four Win+arrows with `RegisterHotKey`). The bench (task 11) found that `RegisterHotKey` refuses every Win+arrow, which Explorer holds, and that with snapping off Windows still handles Win+↑ and Win+↓ but no longer Win+← and Win+→. So:
  - **Win+↑ and Win+↓ are left to Windows.** Berth registers and hooks nothing for them.
  - **Win+← and Win+→** are taken by a `WH_KEYBOARD_LL` hook (`berth_shell::KeyboardHook`), installed only when Berth turned snapping off (`snapping_off`, the same condition as the drag), on a `berth-shell-keyboard` thread that pumps messages. Its callback only gives a verdict (`placement::win_arrows`, pure and tested): Win+← or → pressed with neither Shift, Ctrl nor Alt, not injected, on a window Berth may place, is swallowed and sent over a channel; the release of a swallowed arrow is swallowed too; a held arrow's repeats are swallowed and place nothing more; everything else passes, Win+Shift+← → (move to another screen) included. A `placement-keys` thread (`placement-win-arrows` before issue #67) receives the place and runs the path of Ctrl Alt ← and → (`press`, then `place`), which may wait up to 300 ms for a maximized window. Since issue #67 the same hook and thread carry the Ctrl Alt chords too, and the hook is installed even with snapping on (it then decides the chords only).
  - **Start stays shut.** Windows opens Start on a Win press and release with no other key between, and the arrow it saw was swallowed. When Win is released after a swallow, the hook first sends a neutral key, `0xE8` (unassigned in Microsoft's virtual-key table), down and up with one `SendInput`, then lets the real release through. That is the design of AutoHotkey's `#MenuMaskKey`, which suggests `vkE8`: the mask key is the keypress between Win's press and release, and the release stays the user's. The hook passes every injected event (`LLKHF_INJECTED`), its own neutral key included. Sources: <https://learn.microsoft.com/windows/win32/inputdev/virtual-key-codes>, <https://www.autohotkey.com/docs/v1/lib/_MenuMaskKey.htm>.
  - **Fallback if the bench shows Start opening** (scenario 15): whether Windows handles the neutral key, injected from inside the hook, before the real release it is holding is not documented. The fallback is to swallow Win's real key-up and send E8 down, E8 up and Win up in one `SendInput`, whose events no other input comes between; when fewer than three are sent, let the real key-up through instead, so Win can never stay down. It is the design PowerToys is reported to follow (not checked in its source).
  - **Bench mode, debug builds only** (PR #62). A debug build started with `BERTH_BENCH_INJECTED_AS_PHYSICAL=1`, exactly, reads injected events as physical ones (`win_arrows::bench_mode`), so the Windows bench can play Win+← and → with `SendInput`. Berth's own neutral key, neither an arrow nor Win, still passes. A release build never has the mode: `win_hook` does not even read the variable there (`#[cfg(not(debug_assertions))]`). The log says `placement: bench mode` at start.
  - **Each arrow is followed through every event**, passed or not: the hook cannot tell a first press from an auto-repeat, so only a press of an arrow that was up may place, its repeats follow it, and a release is swallowed only when its press was. An arrow held before Win, or pressed on a window Berth may not place, keeps passing until it is released; otherwise the application would get its press and never its release. A fresh Win press forgets a swallow whose Win release the hook never saw (the secure desktop, an injected release).
  - **Stopped** at a clean exit and at the end of the session with the drag (`placement::stop`). A crash leaves nothing behind: a low-level hook has thread affinity and disappears with its thread (<https://devblogs.microsoft.com/oldnewthing/20150514-00/?p=45601>).
  - The « Fenêtres » page says that the right Alt (AltGr) is never taken; a refused hook is one line in `berth.log`.
- **The active application's menu** (lot 2, Ruling 14): « Ancrer à gauche / à droite » no longer sends Win+← or Win+→. It places the half through Berth, and the shortcut it shows becomes « Ctrl Alt ← » and « Ctrl Alt → ».

### Thirds (lot 6 bis)

Five more places, for portrait screens above all (Rulings refer to the lot 6 bis plan):

- **Orientation** (Rulings 1 and 9). Thirds follow the screen's orientation, read from the monitor's bounds (`Orientation::of`, portrait when taller than wide; a square screen is landscape), not from the free zone, which changes shape with the dock or an app bar. On a portrait screen they are stacked and « first » is the top one; on a landscape screen they sit side by side and « first » is the left one. `target_rect` takes the orientation; halves, quarters, Fill and Centre ignore it.
- **Chords** (Ruling 2): Ctrl Alt D F G for the first, middle and last third; Ctrl Alt R Y for the first two thirds and the last two. The last two were on T until issue #26: another application on the owner's machine holds Ctrl Alt T, so Windows refused it. Y is the key beside T, above G and H, as R sits above D and F; AltGr+Y types nothing on Belgian AZERTY (E stays free: AltGr+E is « € »). They are appended to `PlaceKey::ALL` (so the existing chord indices do not move), registered with the others, shown on the « Fenêtres » page and reported when taken. No settings change (schema stays 5).
- **Rounding** (Ruling 3). Along the split axis: `avail = len − 4m`, `base = avail / 3`, `r = avail % 3`; the remainder goes one pixel each to the last thirds (sizes `base`, `base + (r ≥ 2)`, `base + (r ≥ 1)`), as the right half takes its pixel. A two-thirds is the union of its two thirds and the margin between them, so the pieces tile the zone exactly. Across the axis the frame is the whole zone minus 2m. Values:
  - primary, 125 %, m = 12: widths 1264 (r = 0), x = 12, 1288, 2564; two thirds 2540 wide;
  - primary, gap 6 (m = 7): avail 3812, widths 1270, 1271, 1271, x = 7, 1284, 2562; first two thirds 2548 wide;
  - portrait, 150 %, m = 15: avail 3732, heights 1244 (r = 0), y = 63, 1322, 2581; two thirds 2503 high. At 150 % an even gap gives a multiple of 3 for m, and 3792 is one too, so the portrait screen has no remainder; an odd gap can give one (gap 1: m = 1, remainder 2).
- **Fixed-size and maximized windows** (Ruling 6) need no new path: a fixed-size window centres in the third through `place_frame`, a maximized one is restored first (`restore_and_wait`).
- **`TopHalf` and `BottomHalf`** (Ruling 18) are two more places, appended to `PlaceKey::ALL` (15 in all). They exist for the Ctrl drop zones of a portrait screen and have no chord: `target_rect` gives the half of the free zone along the split axis, minus the margins; the « Fenêtres » page names no key for them.
- **Ctrl Alt ← → stay left and right halves on a portrait screen** (Ruling 4, reported to Nova). They are the same on every screen and predictable; the thirds are the portrait answer. A portrait half is 1057 px wide at 150 %. If this is wrong, the halves stay narrow columns on a portrait screen, and turning them into top and bottom halves would be one `Orientation` branch in `target_rect`.

### Mouse

- **Drag zones** (Ruling 10), on the pointer's screen, within `T = round(8 × scale)` px of the edge of the whole screen:
  - left or right edge on a landscape screen: the top quarter of the free zone gives the top quarter, the bottom quarter gives the bottom quarter, between them the half;
  - left or right edge on a portrait screen (lot 6 bis, Ruling 5): within the top or bottom eighth of the free zone's height (`free.h / 8`) a corner quarter, between them the third at the pointer's height (`free.h / 3`, integer): the top, middle or bottom third. The portrait halves are no longer reached by mouse, only by Ctrl Alt ← →;
  - top edge, away from the left and right edges: fill;
  - bottom edge: nothing.
  - An edge shared with another screen (the pointer crosses it) waits for 400 ms of stillness in the same zone (`SHARED_EDGE_DWELL_MS`); an outer edge acts at once.
- **The drop places on the pointer's screen** (`placement::place_on`). Ruling 9 would pick the screen the window mostly covers, but on a shared edge most of a dragged window hangs over the neighbour: on the owner's machine, the left edge of the primary would place the window on the portrait screen. The drop filters the screens down to the pointer's; the rest of the path is the keyboard's.
- **Drag or resize** (Ruling 11). `berth_shell::MoveSizeHook` reports the start and end of every move or resize loop (`EVENT_SYSTEM_MOVESIZESTART`/`END`, out of context, Berth's process skipped for location changes only since 2026-12-22). A `placement-drag` thread reads the cursor every 16 ms during the loop and posts it to the main thread, which feeds `DragTracker`. As soon as the frame's size changes, the loop is a resize: no preview, nothing at the drop. If the end frame equals the start frame (Escape cancelled), nothing is placed. A cursor reading with the primary button up (`berth_shell::primary_button_down`, swapped buttons honoured) ends the session and hides the preview, so a lost end event never leaves it running.
- **Preview** (Ruling 12; its look is replaced by « Preview as an accent frame (2026-12-16) » below): a `berth_shell::Plate` (empty native window, DWM acrylic with round corners, takes no click and no focus), made at the first drag and reused. It sits just under the dragged window (`Plate::place_below`), on the visible frame of the target, so the margin shows; for a window that cannot be resized, on its own size centred in the place, as the drop puts it (`placement::place_frame`, shared with `plan_move`). It hides at the drop, at a cancel and as soon as the pointer leaves the zone. If DWM refuses the acrylic, the plate keeps DWM's fallback tint (lot 3's finding).

### Settings window (2026-12-22)

The owner asked that the settings window behave as another program's. It is the one Berth window that is resizable, maximizable and placed.

- **One named exception.** `berth_shell::placeable(window, own)` accepts, among this process's windows, only `own`; the app names the settings window in one place (`windows::placeable`). Tiles, menus and panels stay out.
- **Move loops.** The hook on `EVENT_SYSTEM_MOVESIZESTART`/`END` no longer skips Berth's process; the one on location changes still does, as Berth's animations would send an event at every frame. The settings window's own Tauri events stand in for it (`placement::own_moved`), so that the dock hears it maximized or restored.
- **The dock** treats the settings window maximized in front as any other window (`bar::maximized_in_front`). Restored in front of a maximized window, it brings the dock back, as another program's window does.
- **Minimum size** 940 × 560 logical, for the mouse only: tao answers `WM_WINDOWPOSCHANGING` itself, so a placement may go below it. The view then keeps the part list alone at the left (`settings.css`, under 940 px).

### Preview as an accent frame (2026-12-16)

This replaces the plate of Ruling 12 and its dress after the « Transparence » slider (a solid card at 0, a tinted accent glass above), spec `docs/superpowers/specs/2026-12-16-motion-menus-settings-design.md`, lot A §5.

- **What it looks like.** As the mockup draws it: a rounded frame stroked 2 px in Berth's accent colour, filled with the same colour at 12 %, corners 14 px, all three scaled to the screen's DPI (`FrameStyle::at_scale`, tokens `FRAME_STROKE_PX`, `FRAME_FILL_PCT`, `FRAME_RADIUS_PX` in `berth_core::motion`). The accent is the one the user set, light or dark after the worn theme (`surface::accent_rgb`, from the value the views receive; Corail before the first snapshot). It is not a hover wash: those are 16 % dark and 14 % light.
- **Why no glass.** The frame is the same whatever the Transparence. A glass window cannot draw a stroke and a 12 % fill of a colour: the accent's acrylic stayed see-through even at tint 0xff (bench retest 2026-12-16), which is why the plate had to be painted solid at 0. `berth_shell::AccentFrame` is a click-through layered window (`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, the zone layer's kind) composed by Windows from premultiplied pixels through `UpdateLayeredWindow`; no region (`SetWindowRgn`), no click, no focus. `Plate::set_fill` and the solid plate are gone; the dock's plate is unchanged.
- **How it appears.** In `DUR_GHOST_MS` = 160 ms ease-out under `full`: a fade from 0 and `scale(.94)` → 1 about the place's centre; a fade of `DUR_FADE_MS` = 150 ms only under `reduced`; at once under `none` (`placement/ghost.rs`, stepped by the one frame loop under the key `placement-ghost`). Going from one zone to another, it appears again at the new place. Hiding is instant. A fade sends Windows the blend alone; the pixels go again only for a new size or style, or after the frame was hidden.
- **Ctrl.** As before, it stands just under the zone layer while Ctrl is held, and just under the dragged window otherwise; Ctrl pressed or released only moves it in the z-order.
- **Bench.** Its title is « Berth placement » (`ACCENT_FRAME_TITLE`), which the bench's window lister shows instead of « Berth plate » for the preview.
- **A refused frame.** If Windows refuses `AccentFrame::open`, the refusal is logged once and not tried again before the drag ends (`placement::preview::drag_ended`), so a pointer move neither retries nor logs.
- **One frame loop, one exception.** The appearance runs on the one frame loop (`crate::frames`), as the spec asks (« une seule boucle »). The dock's slide (`dock/slide.rs`, ADR 0012) keeps its own `dock-slide` thread: it predates the loop, holds during a drag or the magnifier, and moves two windows in one batch, all tested as they are. It stays until lot B, whose glide is paced like it, decides whether both move onto `frames`; until then two DWM-paced threads may run at once, only while the dock slides.

### Drop zones under Ctrl (lot 6 bis)

Holding Ctrl during a title-bar drag shows drop zones over the pointer's screen (Rulings refer to the lot 6 bis plan, `docs/superpowers/plans/2026-12-07-berth-lot-6b-thirds.md`; mockup `docs/mockups/drag-zones.md`). Rulings 16 and 25 are superseded by 27 and 29.

- **Spatial zones** (Rulings 15, 17, 24). Each zone is drawn where the window will land, hovering it shows its exact place (margin included), and the zones tile the free zone without overlapping. `drop_zone(cursor, zone, margin, orientation, dpi_scale)` takes the margin because `b_0` and `b_1`, the edges between thirds, sit on the margin gaps. `drop_zone_at` runs it on the pointer's screen (`screen_at`), never on a shared edge, so there is no dwell under Ctrl.
- **The reduced set** (Ruling 27, the owner's words: « Garde uniquement /2 sur paysage et /3 et /2 sur portrait »). Landscape: `LeftHalf` and `RightHalf`. Portrait: `TopHalf` and `BottomHalf` in a central band, `FirstThird`, `MiddleThird` and `LastThird` elsewhere. No corners, no `Fill`, no two-thirds.
- **The halves band** (Ruling 28). `HALVES_BAND_HALF = 120` logical px, so the band is the centre `c` ± 120: ± 150 physical px at 125 %, ± 180 at 150 % (240 logical px high). The cuts are along the split axis only; every cell spans the zone across it (`drop_cells`).
- **The band wins over the thirds** (Ruling 29). On a small portrait zone it reaches past `b_0` and `b_1`; the first match wins.
- **Ctrl is read, never taken** (Rulings 20, 21). `berth_shell::ctrl_held` reads `GetAsyncKeyState` (no hook); AltGr, which Windows reports as Ctrl + right Alt, does not count. Ctrl may go down at any moment of the drag, and releasing it returns to the normal edge drag.
- **Cancelling** (Rulings 22, 30). Berth reads no Esc. The way to cancel is to release Ctrl, then press Esc: Windows ends its move loop and puts the window back, Berth sees the end frame equal the start frame, places nothing and closes the zones. Esc with Ctrl held is Ctrl+Esc, which may open Start; a keyboard hook would prevent it and is rejected (Ruling 20).
- **The overlay** (Ruling 23). A `berth_shell::ZoneLayer`: a native layered window, `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, painted with `UpdateLayeredWindow` from premultiplied pixels, placed just under the dragged window. `SetWindowRgn` is never used (CLAUDE.md rule 9). It is opened at the first Ctrl, repainted only when the screen or the accent changes (outline: 2 logical px, in Berth's accent at 50 % with the accent frame's rounded corners; no fill and nothing white, the preview's accent frame under it marks the hovered zone; amended after the owner saw white square zones), and closed with the session; it dies with the process.
- **Why not a webview.** A Tauri window would add a page load and a transparent webview per drag, a second source of truth for the zones, and focus and click-through behaviour to tame. The layer takes pixels from `berth-core`'s cells and does nothing else.

### Windows' snapping

- **Only the edges are turned off** (2026-12-16; this replaces « `SPI_SETWINARRANGING(FALSE)` », which turned the whole arrangement off). Berth sets `SPI_SETDOCKMOVING` (docking at the top, left and right edges) and `SPI_SETSNAPSIZING` (full height when sized to the top or bottom edge) to FALSE, and leaves `SPI_GETWINARRANGING` on. Microsoft Learn makes the restore of a maximized window dragged by its title bar (`SPI_SETDRAGFROMMAXIMIZE`) depend on that switch, so with it off a maximized window could not be moved at all, to another screen or otherwise, before its restore button was pressed. Tried on the owner's machine (Windows 11 build 26300) with the installed Berth: a maximized window is restored and follows the pointer, no snap bar shows at the top, Berth's edges and Win+← → work as before.
- **A drag that begins maximized is a move** (`DragTracker::from_maximized`): Windows restores the window inside the loop, so its size changes, which would otherwise read as a resize and offer no zone. Until the window leaves its maximized frame no zone acts.
- **Taken over only under the guard** (Ruling 13). At start, after the guard and its marker exist, Berth reads the arrangement and the two edge settings before changing anything. Only when the edges snap does Berth first write `RestoreAction::EdgeSnapping { dockMoving, snapSizing }`, the values read, into the guard marker, then turn them off. With no guard, or if the marker cannot be written, nothing is turned off and the log says so. When the arrangement or both edge settings are already off, nothing is written and nothing is given back; a user who turned the whole arrangement off keeps it off, and a maximized window then stays put when dragged. While snapping stays on (no guard, no marker, Windows refused, or unreadable), Berth installs no drag hook and leaves Win+arrows to Windows, so two snapping systems never fight; the Ctrl Alt chords are registered in every case.
- **Session only.** The writes use `SPIF_SENDCHANGE`, without `SPIF_UPDATEINIFILE`: the user's profile is not written. The value goes in both uiParam and pvParam: Microsoft Learn says pvParam carries TRUE or FALSE by value, while other boolean `SPI_SET` actions read uiParam.
- **Given back** at a clean exit and at the end of the session (before the marker goes), by the guard after a crash, and by the next start or `--restore` from a marker left behind. The action writes the values whatever the state, so it is safe twice. If Windows refuses at exit, the action stays in the marker and `clean_exit` applies it again. A marker holds at most one `EdgeSnapping`: one inherited from a crashed run replaces the run's own, so a run after a crash never records « off » over the user's values. `WindowArranging` is still read and applied, for a marker left by Berth 0.9.0 or older.

### The dock

- **The dock is no longer an app bar** (Ruling 2; this replaces ADR 0007's « App bar of the bottom edge, in the guard marker »). It is an always-on-top window placed by plain `SetWindowPos` (`windows::place`, which moves twice when the scale changes, as before), with no reservation. It leaves the guard marker (`RemoveAppBars`) and the strip check after an Explorer restart. The fullscreen notice still comes from the bars' app bars.
- **Hidden before a maximized window, back at the bottom edge** (Ruling 3, the owner's choice). The dock hides while the window in front is maximized on its screen, like the fullscreen rule. It comes back:
  - when that is no longer the case;
  - when the pointer touches the bottom 2 physical px of the screen, even over the maximized window. It leaves again when the pointer rises above its hover rectangle.
  - `Core::dock_reveal` tells « hidden for a maximized window » (watched) from « hidden for fullscreen » (not watched); the `dock-cursor` thread runs the pure `reveal_step` and posts only changes. A maximized window being moved is checked again (`placement::moved`, on the drag hook's `Moved` events), so the dock follows it without a second hook.
  - The other option, a dock that comes back only when the window does, was set aside: a maximized application would make the dock unreachable.
- **Windows already maximized at start and at exit** (Ruling 19): the work area changes both times (the dock stops reserving, then the native taskbar comes back). Windows fits maximized windows to each new work area itself; Berth does not touch them.

### Out of this lot

Ruling 20: giving a placed window its earlier size when it is dragged elsewhere; moving a window to another screen by keyboard.

## Consequences

- **A maximized window covers the bottom of the screen.** It goes from under the bar to the bottom edge; the dock hides in front of it and comes back at the edge. A pointer resting at the bottom of a page brings the dock up, as Windows' and macOS's auto-hide do.
- **A window not maximized but stuck to the bottom passes under the dock**, as hand-placed windows always did. Berth's own placement stops above the dock.
- **The guard owns one more value.** Snapping is given back at exit, by the guard after a crash and at the next start; the marker records it before it is turned off, so a crash between the two never loses it.
- **Alt+Space keeps its own hotkey thread** (`Hotkey::alt_space`, lot 5), untouched and bench-validated; the placement chords no longer register anything.
- **Every key of the session passes through Berth.** The keyboard hook sees each key event before any application, and lets through all but the Ctrl left-Alt chords and, with snapping off, the Win+arrows. It must answer within `LowLevelHooksTimeout` (`HKCU\Control Panel\Desktop`, at most 1000 ms since Windows 10 1709); past it, Windows removes the hook silently and Berth cannot know (<https://learn.microsoft.com/windows/win32/winmsg/lowlevelkeyboardproc>). The callback therefore reads the modifiers and, only for a Win+arrow press or a chord press, whether the window in front may be placed (styles, class, DWM cloak: no message sent to any window), and hands the placement to another thread. If the hook is removed, the Ctrl Alt chords and, with snapping off, Win+← and Win+→ do nothing until Berth restarts.
- **ADR 0007's app bar consequences are gone**: no strip kept under a fullscreen window, no origin pin needed for the dock (the bars keep theirs, ADR 0005), no lift by Explorer.

### Limits

- **Windows' snap layouts menu shows over the maximize button while Berth runs**, and places windows without Berth's margin: it goes with the arrangement, which stays on since 2026-12-16. The snap bar at the top does not show.
- **Win+← and Win+→ depend on the hook.** If Windows refuses it, or removes it after a timeout, they do nothing while Berth runs (snapping is off); a refusal is one line in `berth.log`, a removal is not seen. The Ctrl Alt chords depend on it too, since issue #67, whatever the snapping.
- **A missed arrow release costs one press.** When the hook never sees the release of an arrow that went through (focus moved to an elevated window, the secure desktop came up), the next Win+← or Win+→ with that arrow passes through and places nothing; its own release resets the state, so the press after it works. No key is ever left down.
- **The neutral key may be blocked.** `SendInput` is subject to UIPI and fails silently in front of an elevated window (<https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-sendinput>); Start may then open at Win's release. Nothing else is affected: Win's real release always passes.
- **An unreadable marker gives no snapping back.** The guard treats an unreadable marker as empty and removes it (ADR 0003), so the value it held is lost. Because the switch is for the session only, snapping should come back at the next sign-out and sign-in, and it can be turned back on in Windows' settings until then. Both are expected, not measured; the bench confirms them (scenario 8).
- **The session-only switch comes back at sign-out.** That is the safety net above, and also a limit: if Explorer reads the setting only from the profile, turning it off for the session may not be enough (see the bench).
- **Portrait halves stay columns.** Ctrl Alt ← → give narrow left and right halves on a portrait screen (Ruling 4); the thirds are the way to stacked places.
- **Two-thirds have no mouse gesture** (lot 6 bis, Ruling 5): only Ctrl Alt R and T place them.
- **No labels in the Ctrl drop zones**: outlines and a fill only.
- **Corners, `Fill` and the two-thirds have no Ctrl drop zone** (Ruling 27); they stay on the keyboard, and the edge drag still gives corners and `Fill` once Ctrl is released.
- **Ctrl+Esc may open Start** (Ruling 30). A Ctrl drag is cancelled by releasing Ctrl, then Esc, with no hook.
- **AltGr never shows the zones**: Windows reports it as Ctrl + right Alt, and Berth ignores Ctrl then.
- **A small portrait zone has no middle-third drop zone** (Ruling 29): at 480 × 640 logical px at 100 % the halves band covers it. Ctrl Alt F still reaches it.
- **A drag that ends on its start frame is a cancel**: nothing is placed, so a drop that would give the window's own frame does nothing.
- **On a shared edge of a portrait screen, the dwell restarts between thirds.** Each third is its own zone, so moving from one third to another while still on a shared edge waits 400 ms again.
- **Ctrl Alt R, not E.** Windows reports AltGr as Ctrl + right Alt, so a Ctrl Alt E hotkey fires on AltGr+E, which types « € » on the owner's Belgian AZERTY layout. R has no AltGr character there and sits next to E and T. The bench checks that no AltGr character is lost (scenario 20).
- A window without a system title bar (some Electron applications) is never placed, by keyboard or mouse. An application whose invisible borders change when it is restored lands a few pixels off.
- The preview's theme and accent are read each time it comes into view: a change shows at the next drag, not during one.

### To measure on the bench (task 11; scenarios 21 to 26 below)

On the owner's machine (primary at 125 %, portrait at 150 %), with a test window made by the bench (resizable, titled « berth-lot6-test ») and a fixed-size one; `bt fg` must name the test window before every key or drag. Measured by the probe (`--window <hwnd>`):

1. Ctrl Alt ← and → on the primary: frame 12 px from the edges and the dock, equal halves. Margin 0, then 24: 0 and 30 px.
2. Ctrl Alt ↑ and ↓: fill; centre, size kept.
3. Ctrl Alt U I J K: four quarters, 12 px apart.
4. The same on the portrait screen: 15 px.
5. A maximized window, then Ctrl Alt ←: restored, then placed.
6. The fixed-size window, then Ctrl Alt U: centred in the quarter.
7. Drag by the title bar: to the primary's right edge, the preview visible during the drag (capture), then the half; to the top, fill; top-right corner, quarter; the shared left edge, the half only after the dwell; a resize by an edge, nothing.
8. Snapping off while Berth runs: a drag to the top shows no Windows snap bar. Given back after `berth-win stop`, read by the probe. If the session-only switch is not enough, apply Ruling 13's fallback (`SPIF_UPDATEINIFILE`, and the guard gives the profile value back too) and record it here.
9. Maximize the test window: its frame runs from under the bar to the bottom of the screen; the dock hides; the pointer at the bottom brings it back and rising sends it away; restoring the window brings it back.
10. Widget tiles: none under the dock.
11. The active application's menu on the test window: « Ancrer à gauche » places the half.
12. Simulated crash (the debug process killed by pid) during a drag, with the preview shown: the preview goes with the process; the guard gives snapping back to its earlier value, and the native taskbar.
13. A test window maximized before Berth starts: at start it reaches the bottom of the screen; at exit it stops above the native taskbar given back.
14. Win+← → ↑ ↓ on the test window: halves, maximize, restore then minimize. A refused Win chord is recorded here.
    Bench result: `RegisterHotKey` refused all four (« placement: Win+← could not be registered »); with snapping off, Win+↑ ↓ still worked and Win+← → did nothing. Task 13 replaces them by the keyboard hook above.
15. (Task 13) Win+← and Win+→ on the test window, through the hook: halves with the margin; Start does not open at Win's release; held down, one placement; Win+Shift+← moves the window to the other screen as Windows does; Win+↑ ↓ still Windows'. Not measured yet.

Lot 6 bis (thirds), to run in task 5 of that lot; `bt fg` must still name the test window first:

16. Ctrl Alt D F G R Y on the primary: the frames of the Rounding list above at m = 12; then gap 6 (m = 7), Ctrl Alt F and G: `(1284, 47, 1271, 2021)` and `(2562, 47, 1271, 2021)`.
17. The same five on the portrait screen at m = 15.
18. The fixed-size window, Ctrl Alt D on the portrait screen: centred in the top third. A maximized test window, Ctrl Alt F: restored, then the middle third.
19. Portrait drag:
    - outer left edge at three heights: the three thirds, with the preview;
    - the two corners: the quarters;
    - the top: Fill;
    - the shared right edge: a third only after the dwell.
20. Landscape drags unchanged: the primary's right edge gives the half and the corner quarters, as in scenario 7. AltGr on every placement key (D F G R Y U I J K and E): none may lose its character on Belgian AZERTY; in a bench text box, AltGr+E types « € » and AltGr+R types what it typed before Berth.

Ctrl drop zones (lot 6 bis, tasks 5 and 9; bench scenarios 10 to 15 of the plan):
21. Ctrl drag on the primary: the layer covers `(0, 40, 3840, 2035)`, click-through, with one stroke at x = 1920; the left half's points give `(12, 52, 1902, 2011)` and the right half's `(1926, 52, 1902, 2011)`, corners and top included; release at (1000, 1000): `(12, 52, 1902, 2011)`. AltGr held instead of Ctrl: no layer.
22. The same on the portrait screen, one point per zone: the three thirds `(-2145, 63, 2130, 1244)`, `(-2145, 1322, 2130, 1244)` (both pieces), `(-2145, 2581, 2130, 1244)`, and the halves band from y = 1764 to 2124; release at `(-1000, 1850)`: `TopHalf (-2145, 63, 2130, 1873)`; at `(-1000, 2050)`: `BottomHalf (-2145, 1951, 2130, 1874)`.
23. Ctrl released before the button: the layer goes; the right edge of the primary then gives the half as in scenario 7; on the shared edge, the dwell starts again.
24. Cancelling a Ctrl drag as the spec says: Ctrl released, then Esc: the window back where it was, nothing placed, the layer gone; « cancelled » in the log when an edge zone was active at the Esc (Ruling 30). Esc with Ctrl held (Ctrl+Esc): what opened, if anything, is recorded.
25. Debug process killed during a Ctrl drag: the layer and the plate go with it; snapping and the native taskbar come back through the guard.
26. A Ctrl drag of an Explorer window to a third: placed, and nothing else happens (no file copied or selected, no other window, no menu).

Bench results, 2026-12-07 (`docs/recette/lot-6.md`):
- scenarios 1 to 4, 6, 7, 8 and 11 to 13 passed as written: 12 px at 125 %, 15 px at 150 %, 0 and 30 px at margins 0 and 24;
- the session-only switch was enough: Explorer showed no snap bar, so Ruling 13's fallback was not applied;
- the WinEvent hook delivered the start, moves and end of a drag;
- the guard restored 4 actions after the crash, snapping included;
- scenarios 5 and 9 each found a defect, fixed after the bench and not yet re-measured;
- a window that is not DPI-aware lands within 1 px, because Windows rounds its coordinates; a per-monitor v2 window lands on the pixel.
