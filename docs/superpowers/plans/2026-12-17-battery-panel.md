# Battery module in the control center — implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a « Batterie » module under Luminosité in the control center: percent, a gauge, a French state line with the time left, and a link to Windows' power page.

**Architecture:** `berth-shell` reads two more fields from the same `GetSystemPowerStatus` call (Windows' charging flag and the time left, rounded to 5 min) into a `Battery` struct; the app crate maps it to `berth-core`'s `BatteryView` (new `filling`, `minutesLeft`); the view formats the state line in a pure function and renders `BatteryModule` when `status.battery` is not null. A new `power` Settings page goes through the existing `open_system_page` command.

**Tech Stack:** Rust (windows crate, serde), React 19 + TS strict, Vitest + Testing Library.

**Spec:** `docs/superpowers/specs/2026-12-17-battery-panel-design.md`; mockup `docs/mockups/berth-battery-panel.html` (variant A).

## Global Constraints

- Visible strings in French, exactly: « Batterie », « Options d'alimentation », « En charge », « Branchée, chargée », « Branchée », « Sur batterie », « Batterie faible », « environ 3 h 10 », « environ 45 min ».
- `BatteryView.charging` keeps its meaning (« plugged in », drives the bar's bolt). New: `filling: bool` (Windows' charging flag), `minutes_left: Option<u32>` → JSON `minutesLeft: number | null`.
- Low battery: `percent < 20` and not plugged.
- Settings page `power` → `ms-settings:powersleep`.
- `unsafe`/Win32 only in `berth-shell`. Snapshot fixture keeps `"battery": null` (unchanged).

## Review Focus

1. `BatteryLifeTime == 0xFFFFFFFF` (always on AC, briefly after unplugging) → `minutes_left: None`, text « Sur batterie » with no time. Test in Task 1 and Task 3.
2. Time under 5 min rounds to 0 → « environ 0 min » would read oddly; show « moins de 5 min ». Test in Task 3.
3. Plugged, not filling, below 100 % (charge limit) → « Branchée », never « En charge ». Test in Task 3.
4. Old snapshot without `filling`/`minutesLeft` → guard rejects it (same app version ships both sides, so rejection is right). Test in Task 2.
5. Battery disappears (`null`) while the panel is open → module removed, no crash. Test in Task 4.

---

### Task 1: Shell reads the charging flag and the time left

**Files:** Modify `crates/berth-shell/src/status/power.rs`, `status/mod.rs` (`SystemStatus.battery: Option<Battery>`, new `pub struct Battery { percent: u8, plugged: bool, charging: bool, minutes_left: Option<u32> }`), `status/coalesce.rs` if it builds one, `lib.rs` (export `Battery`), `system_settings.rs` (`SettingsPage::Power` → `"ms-settings:powersleep"`), `README.md`.

**Interfaces — Produces:** `berth_shell::Battery`, `SettingsPage::Power`. `battery_from(ac_line: u8, flag: u8, percent: u8, life_secs: u32) -> Option<Battery>`.

- [ ] Tests in `power.rs`: existing ones adapted; `charging_flag_and_charger_are_kept_apart` (`battery_from(1, 1, 80, u32::MAX)` → plugged true, charging false; `(0, 8, 80, ..)` → plugged true, charging true); `time_left_rounds_to_five_minutes` (`11_250` s → `Some(190)`, `149` s → `Some(0)`, `u32::MAX` → `None`).
- [ ] Implement: `minutes_left = (life_secs != u32::MAX).then(|| life_secs.saturating_add(150) / 300 * 5)` (nearest 5 min).
- [ ] Verify: `RUSTUP_TOOLCHAIN=stable cargo xwin test -p berth-shell --target x86_64-pc-windows-msvc --locked --lib --no-run`, run the exe with filter `status::power`; clippy `-p berth-shell --target x86_64-pc-windows-msvc --all-targets -- -D warnings`.

### Task 2: Core view, app mapping, page, TS contract

**Files:** `crates/berth-core/src/bar/status.rs` (`BatteryView { percent, charging, filling, minutes_left }`), `apps/berth/src-tauri/src/status.rs` (map `Battery` → `BatteryView`, `charging = plugged`, `filling = charging`), `apps/berth/src-tauri/src/commands/control.rs` (`SystemPage::Power`), `packages/widgets/src/snapshot.ts`, `packages/widgets/src/barGuards.ts`, `apps/berth/src/lib/ipc.ts` (`SystemPage` gains `"power"`), the TS test literals that build a battery.

- [ ] Rust test `battery_view_serializes_minutes_left` in core `status.rs`: `{"percent":72,"charging":false,"filling":false,"minutesLeft":190}`; app test asserts the mapping; `system_pages_map_to_their_settings_page` gains `("\"power\"", SettingsPage::Power)`.
- [ ] TS guard test in `apps/berth/src/lib/snapshot.test.ts`: a battery without `filling` or with `minutesLeft: "x"` is rejected.
- [ ] Verify: `cargo test -p berth-core`, `cargo xwin clippy -p berth`, `pnpm -r exec tsc --noEmit`, `pnpm -r test`.

### Task 3: State line

**Files:** `apps/berth/src/views/bar/control/battery.ts` + `battery.test.ts`.

**Interfaces — Produces:** `batteryNote(battery: NonNullable<StatusView["battery"]>): { text: string; low: boolean }`.

- [ ] Tests: filling → « En charge »; plugged at 100 → « Branchée, chargée »; plugged 80 not filling → « Branchée »; on battery 190 min → « Sur batterie · environ 3 h 10 »; 120 → « … environ 2 h »; 45 → « … environ 45 min »; 0 → « … moins de 5 min »; null → « Sur batterie »; 12 % with 25 min → `{ text: "Batterie faible · environ 25 min", low: true }`; 12 % plugged → not low.
- [ ] Implement; minutes ≥ 60 as `${h} h ${mm}` with two-digit minutes, `${h} h` when 0.

### Task 4: BatteryModule in the panel

**Files:** `control/BatteryModule.tsx`, `control/control.css` (`.berth-cc-battery`, `.berth-cc-percent` 28 px/500, `.berth-cc-gauge` 8 px radius 4 track `--cc-off`, fill `--at-coral`, `.berth-cc-note[data-low]` coral; forced colours outline), `ControlCenter.tsx`, `ControlCenter.test.tsx`.

**Interfaces — Consumes:** `batteryNote`, `intents.openSystemPage("power")`, `ClosedBy`.

- [ ] Tests: no module when `battery: null`; with `{percent: 72, charging: false, filling: false, minutesLeft: 190}` → text « 72 % », meter named « Batterie » with `aria-valuenow="72"`, note « Sur batterie · environ 3 h 10 »; clicking « Options d'alimentation » sends `open_system_page` `{page:"power"}` and `onClose("page")`; rerender with `battery: null` removes it.
- [ ] Render check with `tools/render` (or the Vite dev page) against the mockup, dark and light.

### Task 5: Docs

- [ ] Shell spec « Centre de contrôle »: add the Batterie module line with the link to the new spec; `apps/berth/README.md` control center sentence; `berth-shell/README.md` `SettingsPage::Power` and `Battery`.
- [ ] Full gate here: `cargo fmt --all -- --check`, `cargo clippy -p berth-core --all-targets -- -D warnings`, `pnpm exec eslint .`, `pnpm format:check`, `pnpm exec typedoc`.
