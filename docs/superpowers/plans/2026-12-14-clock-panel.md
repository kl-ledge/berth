# Clock Panel Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Clicking the date and time in the top bar opens a panel with the time to the second and a month calendar browsable with ‹ › arrows.

**Architecture:** The bar clock becomes a button and a new bar menu `"clock"` of `useOpenMenu`, like the control center: Rust already grows the bar window while any bar menu is open, so no Rust change. The panel is a React portal (`ClockPanel`) that ticks every second only while mounted; the 6-week grid is a pure function.

**Tech Stack:** React 19, TypeScript strict, Vitest + Testing Library (jsdom), CSS with the Établi tokens (`--at-*`).

**Spec:** `docs/superpowers/specs/2026-12-14-clock-panel-design.md` · mockup `docs/mockups/berth-clock-panel.html`

## Global Constraints

- Strings a person sees, `aria-label`s included, are French; code, identifiers and doc comments are English.
- Every exported function, type and component has a TSDoc comment (`@param`, `@returns`): `pnpm exec typedoc` treats warnings as errors.
- No Rust, Tauri command, capability or dependency change.
- Panel: width 308 px, radius 22, padding 10, 10 px between modules, 8 px from the right edge, top `Math.round(32 * pct / 100) + 6`; material `.berth-panel`; modules like `.berth-cc-module` (ink 6 % dark, 4 % light, radius 14).
- Time `HH:MM:SS`, 40 px, tabular digits, seconds in `--at-ink2`; long date « Lundi 14 décembre 2026 »; « Semaine N » in `--at-ink2`.
- Calendar: title « Décembre 2026 », « Aujourd'hui » only outside the current month, arrows labelled « Mois précédent » / « Mois suivant », initials L M M J V S D, ISO week column on the left, always 6 rows, neighbouring months' days in `--at-ink2` at 55 % opacity, today a coral pill (`--at-coral` on `--at-coral-ink`, weight 600, `aria-current="date"`).
- Gates before each commit: `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm format:check`, and the package's Vitest run.

## Review Focus

- Midnight while the panel is open: today's pill, the long date and « Semaine N » move to the new day, and « Aujourd'hui » appears if that left the month on display (test in Task 3).
- Browsing across a year boundary: Décembre 2026 → Janvier 2027 and back, twelve steps back lands on Décembre 2025 (test in Task 3).
- Opening the clock while the control center is open replaces it, with a single `bar_panel {open: true}` sent (test in Task 4).
- Bar scale other than 100 %: the panel sits under the scaled bar (test in Task 4).
- Closing the panel stops the per-second timer: no timer left after unmount (test in Task 1).

---

### Task 1: Per-second cadence for `useNow`

**Files:**
- Modify: `apps/berth/src/lib/useNow.ts`
- Create: `apps/berth/src/lib/useNow.test.tsx`

**Interfaces:**
- Produces: `useNow(cadence?: "minute" | "second"): Date` — default `"minute"`, behaviour of existing callers unchanged; both cadences fire on the exact boundary (next whole second / whole minute).

- [ ] **Step 0: Branch and commit the design**

```bash
git switch -c feat/clock-panel
git add docs/mockups/berth-clock-panel.html docs/superpowers/specs/2026-12-14-clock-panel-design.md docs/superpowers/plans/2026-12-14-clock-panel.md
git commit -m "docs: add the clock panel design, mockup and plan"
```

- [ ] **Step 1: Write the failing tests** (`renderHook` from Testing Library, `vi.useFakeTimers({ now: new Date(2026, 11, 14, 14, 32, 10, 250) })`, `act(() => vi.advanceTimersByTime(ms))`)

```ts
test("by default, changes on the exact minute and not before", () => {
  const { result } = renderHook(() => useNow());
  act(() => vi.advanceTimersByTime(49_749));
  expect(result.current.getMinutes()).toBe(32);
  act(() => vi.advanceTimersByTime(1));
  expect(result.current.getMinutes()).toBe(33);
  expect(result.current.getSeconds()).toBe(0);
});

test("per second, changes on each exact second", () => {
  const { result } = renderHook(() => useNow("second"));
  act(() => vi.advanceTimersByTime(750));
  expect(result.current.getSeconds()).toBe(11);
  act(() => vi.advanceTimersByTime(1000));
  expect(result.current.getSeconds()).toBe(12);
});

test("unmounting leaves no timer behind", () => {
  const { unmount } = renderHook(() => useNow("second"));
  unmount();
  expect(vi.getTimerCount()).toBe(0);
});
```

- [ ] **Step 2: Run them, expect the second test to fail** (`useNow` ignores its argument)

Run: `pnpm --filter @berth/app exec vitest run src/lib/useNow.test.tsx`

- [ ] **Step 3: Implement the `cadence` parameter in `useNow.ts`** — period 1 000 or 60 000 ms, next delay `period - (elapsed within the period)`; `cadence` in the effect's dependencies. Update the TSDoc.

- [ ] **Step 4: Run the file again, expect PASS; then `pnpm --filter @berth/app test`, expect all green**

- [ ] **Step 5: Commit**

```bash
git add apps/berth/src/lib/useNow.ts apps/berth/src/lib/useNow.test.tsx
git commit -m "feat: let useNow tick every second"
```

---

### Task 2: Six-week month grid

**Files:**
- Modify: `packages/widgets/src/index.ts` (export `isoWeek` from `./calendar/month`)
- Create: `apps/berth/src/views/bar/clock/weeks.ts`, `apps/berth/src/views/bar/clock/weeks.test.ts`

**Interfaces:**
- Consumes: `isoWeek(date: Date): number` from `@berth/widgets`.
- Produces:
  - `interface DayCell { date: Date; inMonth: boolean }`
  - `interface WeekRow { week: number; days: DayCell[] }` — `week` is the ISO week of the row's Monday
  - `monthWeeks(year: number, month: number): WeekRow[]` — `month` 0-based; always 6 rows of 7 days, starting on the Monday on or before the 1st; local dates at midnight, never through UTC.

- [ ] **Step 1: Write the failing tests**

```ts
const ymd = (d: Date) => [d.getFullYear(), d.getMonth() + 1, d.getDate()];

test("December 2026 starts on Monday 30 November and ends on 10 January", () => {
  const rows = monthWeeks(2026, 11);
  expect(rows).toHaveLength(6);
  expect(rows.every((row) => row.days.length === 7)).toBe(true);
  expect(ymd(rows[0].days[0].date)).toEqual([2026, 11, 30]);
  expect(rows[0].days[0].inMonth).toBe(false);
  expect(rows[0].days[1].inMonth).toBe(true);
  expect(ymd(rows[5].days[6].date)).toEqual([2027, 1, 10]);
  expect(rows.map((row) => row.week)).toEqual([49, 50, 51, 52, 53, 1]);
});

test("a month starting on a Monday starts on its 1st and still has six rows", () => {
  const rows = monthWeeks(2027, 1); // February 2027
  expect(ymd(rows[0].days[0].date)).toEqual([2027, 2, 1]);
  expect(rows[0].days[0].inMonth).toBe(true);
  expect(ymd(rows[5].days[6].date)).toEqual([2027, 3, 14]);
});

test("the days run one after the other across the daylight-saving change", () => {
  const days = monthWeeks(2027, 2).flatMap((row) => row.days.map((cell) => cell.date)); // March 2027
  days.slice(1).forEach((day, i) => {
    const next = new Date(days[i].getFullYear(), days[i].getMonth(), days[i].getDate() + 1);
    expect(ymd(day)).toEqual(ymd(next));
  });
});
```

- [ ] **Step 2: Run them, expect FAIL** (module missing)

Run: `pnpm --filter @berth/app exec vitest run src/views/bar/clock/weeks.test.ts`

- [ ] **Step 3: Export `isoWeek` and implement `monthWeeks`** — build each date with `new Date(y, m, d + offset)`, as `month.ts` does.

- [ ] **Step 4: Run again, expect PASS; then `pnpm -r test` and `pnpm exec typedoc`**

- [ ] **Step 5: Commit**

```bash
git add packages/widgets/src/index.ts apps/berth/src/views/bar/clock/weeks.ts apps/berth/src/views/bar/clock/weeks.test.ts
git commit -m "feat: lay out a month on six weeks for the clock panel"
```

---

### Task 3: The clock panel

**Files:**
- Create: `apps/berth/src/views/bar/panelDialog.ts` (shared dialog behaviour)
- Modify: `apps/berth/src/views/bar/control/ControlCenter.tsx` (use it; its tests must stay green unchanged)
- Create: `apps/berth/src/views/bar/clock/format.ts`, `format.test.ts`, `ClockPanel.tsx`, `ClockPanel.test.tsx`, `clock.css`

**Interfaces:**
- Consumes: `useNow("second")` (Task 1), `monthWeeks` (Task 2), `isoWeek` from `@berth/widgets`.
- Produces:
  - in `panelDialog.ts`: `PANEL_TAB_STOPS` (the selector now in `ControlCenter.tsx`), `usePressOutside(panel: RefObject<HTMLElement | null>, onOutside: () => void): void` (capture-phase `pointerdown`, ignores the panel and any `[aria-haspopup]`), `cycleTab(event: KeyboardEvent<HTMLElement>): void` (Tab / Shift+Tab wrap inside `event.currentTarget`) — moved out of `ControlCenter.tsx` as they are.
  - in `format.ts`: `formatLongDate(now: Date): string` → « Lundi 14 décembre 2026 »; `formatMonthTitle(year: number, month: number): string` → « Décembre 2026 ».
  - in `ClockPanel.tsx`: `CLOCK_PANEL_WIDTH = 308`; `type ClockClosedBy = "escape" | "outside"`; `interface ClockPanelProps { top: number; focusFirst: boolean; onClose: (by: ClockClosedBy) => void }`; `ClockPanel(props): JSX.Element` — `role="dialog"`, `aria-label="Date et heure"`, `tabIndex={-1}`, classes `berth-panel berth-clock`, style `{ top, width: CLOCK_PANEL_WIDTH }`.

Behaviour the tests pin: the month on display is local state initialised from the current month on mount (the panel unmounts on close, so each opening starts on the current month); « Aujourd'hui » is not rendered in the current month; ‹ › and PageUp / PageDown on the dialog move one month; Escape → `onClose("escape")`; on mount, focus goes to the first tab stop if `focusFirst` (« Mois précédent », since « Aujourd'hui » is absent), else to the dialog. Day cells are `<span>`s, not buttons; the week number and the initials are `aria-hidden`.

- [ ] **Step 1: Move the Tab cycle and the outside press into `panelDialog.ts`, use them in `ControlCenter.tsx`; run `pnpm --filter @berth/app exec vitest run src/views/bar/control`, expect PASS with no test edited; commit**

```bash
git add apps/berth/src/views/bar/panelDialog.ts apps/berth/src/views/bar/control/ControlCenter.tsx
git commit -m "refactor: share the bar panels' Tab cycle and outside press"
```

- [ ] **Step 2: Write the failing tests** — `format.test.ts`:

```ts
test("long date and month title start with a capital", () => {
  expect(formatLongDate(new Date(2026, 11, 14))).toBe("Lundi 14 décembre 2026");
  expect(formatMonthTitle(2026, 11)).toBe("Décembre 2026");
  expect(formatMonthTitle(2027, 0)).toBe("Janvier 2027");
});
```

`ClockPanel.test.tsx` (jsdom; `vi.useFakeTimers({ now: new Date(2026, 11, 14, 16, 0, 33) })`; render the panel next to a plain « Ailleurs » button and an `aria-haspopup="dialog"` « Horloge » button, as `ControlCenter.test.tsx` does; `title = () => dialog.querySelector(".berth-clock-title")?.textContent`):

```ts
test("shows the time to the second, the long date and the week, under the bar", () => {
  expect(dialog.style.top).toBe("38px");
  expect(dialog.textContent).toContain("16:00:33");
  expect(dialog.textContent).toContain("Lundi 14 décembre 2026");
  expect(dialog.textContent).toContain("Semaine 51");
});

test("the time moves on every second", () => {
  act(() => vi.advanceTimersByTime(1000));
  expect(dialog.textContent).toContain("16:00:34");
});

test("the current month on six weeks, today marked, no « Aujourd'hui »", () => {
  expect(title()).toBe("Décembre 2026");
  expect(dialog.querySelectorAll(".berth-clock-day")).toHaveLength(42);
  expect(dialog.querySelector('[aria-current="date"]')?.textContent).toBe("14");
  expect(screen.queryByRole("button", { name: "Aujourd'hui" })).toBeNull();
});

test("the arrows change month across the year; « Aujourd'hui » comes back", () => {
  fireEvent.click(screen.getByRole("button", { name: "Mois suivant" }));
  expect(title()).toBe("Janvier 2027");
  expect(dialog.querySelector('[aria-current="date"]')).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Aujourd'hui" }));
  expect(title()).toBe("Décembre 2026");
  for (let i = 0; i < 12; i++) fireEvent.click(screen.getByRole("button", { name: "Mois précédent" }));
  expect(title()).toBe("Décembre 2025");
});

test("PageUp and PageDown change month", () => {
  fireEvent.keyDown(dialog, { key: "PageUp" });
  expect(title()).toBe("Novembre 2026");
  fireEvent.keyDown(dialog, { key: "PageDown" });
  fireEvent.keyDown(dialog, { key: "PageDown" });
  expect(title()).toBe("Janvier 2027");
});

test("at midnight on 31 December the day moves, the month on display stays", () => {
  // own render, with now = new Date(2026, 11, 31, 23, 59, 59)
  act(() => vi.advanceTimersByTime(1000));
  expect(dialog.textContent).toContain("Vendredi 1 janvier 2027");
  expect(title()).toBe("Décembre 2026");
  expect(screen.getByRole("button", { name: "Aujourd'hui" })).toBeTruthy();
  expect(dialog.querySelector('[aria-current="date"]')?.textContent).toBe("1");
});

test("focus: the dialog from the pointer, « Mois précédent » from the keyboard", () => { /* two renders */ });
test("Escape closes with « escape »; a press outside with « outside », not on a popup button", () => { /* as ControlCenter.test */ });
test("Tab and Shift+Tab cycle inside the panel", () => { /* as ControlCenter.test */ });
```

- [ ] **Step 3: Run them, expect FAIL** (modules missing)

Run: `pnpm --filter @berth/app exec vitest run src/views/bar/clock`

- [ ] **Step 4: Implement `format.ts`, `ClockPanel.tsx` and `clock.css`** — markup and class names after the mockup: `.berth-clock` (fixed, right 8, the Global Constraints sizes), `.berth-clock-module`, `.berth-clock-time` (with `.berth-clock-seconds`), `.berth-clock-title`, `.berth-clock-day` (`.berth-clock-out` for neighbouring months), the week column; light theme overrides as in `control.css`. Import `clock.css` from `ClockPanel.tsx`.

- [ ] **Step 5: Run the clock tests, expect PASS; then `pnpm --filter @berth/app test`, tsc, eslint, `pnpm format:check`, typedoc**

- [ ] **Step 6: Commit**

```bash
git add apps/berth/src/views/bar/clock
git commit -m "feat: add the clock panel with the time to the second and a month calendar"
```

---

### Task 4: The bar clock opens the panel

**Files:**
- Modify: `apps/berth/src/views/bar/useOpenMenu.ts` (`BarMenu` gains `"clock"`, doc comment updated)
- Modify: `apps/berth/src/views/bar/Clock.tsx`, `apps/berth/src/views/bar/BarWindow.tsx` (`<Clock pct={pct} menus={menus} />`), `apps/berth/src/views/bar/bar.css` (`.berth-bar-clock time { display: contents }` so the gap still applies)
- Modify: `apps/berth/src/views/bar/Clock.test.tsx`
- Modify: `docs/superpowers/specs/2026-12-06-berth-shell-design.md` (one line in the top bar section: a click on the date and time opens the clock panel, link to the clock panel design)

**Interfaces:**
- Consumes: `ClockPanel`, `ClockClosedBy` (Task 3); `OpenMenuState` from `useOpenMenu.ts`.
- Produces: `interface ClockProps { pct: number; menus: OpenMenuState }`; `Clock(props)` renders `<button class="bb berth-bar-clock" aria-haspopup="dialog" aria-expanded>` wrapping the existing `<time dateTime>` with its two spans (no `aria-label`: the visible date and time are its name), and, while `menus.open?.menu === "clock"`, `ClockPanel` in a portal on `document.body` at `top = Math.round((32 * pct) / 100) + 6`. Click toggles (`show("clock", event.detail === 0)` / `close()`), ↓ opens with `focusFirst`, Escape closes and refocuses the button — same code shape as `Status.tsx`. `formatBarDate` / `formatBarTime` keep their tests.

- [ ] **Step 1: Write the failing tests** in `Clock.test.tsx` — keep the two format tests; replace the render test with bar-level ones using `renderBar`, `resetFake`, `sentBy` and the three Tauri mocks of `Status.test.tsx`, under `vi.useFakeTimers({ now: new Date(2026, 11, 6, 14, 32, 10), toFake: ["Date"] })` (only `Date`, so `findByRole` keeps real timers); `clock = () => screen.getByRole("button", { name: /14:32/ })`:

```ts
test("the date and time are one button that opens and closes the clock panel", async () => {
  await renderBar();
  expect(clock().textContent).toBe("dim. 6 déc.14:32");
  expect(clock().querySelector("time")?.getAttribute("datetime")).toBe("2026-12-06T14:32");
  expect(clock().getAttribute("aria-haspopup")).toBe("dialog");
  fireEvent.click(clock());
  expect(sentBy(invoke)).toContainEqual(["bar_panel", { open: true }]);
  expect(screen.getByRole("dialog", { name: "Date et heure" }).style.top).toBe("38px");
  expect(clock().getAttribute("aria-expanded")).toBe("true");
  fireEvent.pointerDown(clock());
  fireEvent.click(clock());
  expect(sentBy(invoke)).toContainEqual(["bar_panel", { open: false }]);
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("↓ opens it on « Mois précédent »; Escape closes it and gives the focus back", async () => { /* as Status.test */ });

test("opening it while the control center is open replaces the control center", async () => {
  await renderBar();
  fireEvent.click(screen.getByRole("button", { name: /^Centre de contrôle/ }));
  fireEvent.pointerDown(clock());
  fireEvent.click(clock());
  expect(screen.getAllByRole("dialog").map((d) => d.getAttribute("aria-label"))).toEqual(["Date et heure"]);
  expect(sentBy(invoke).filter(([name, args]) => name === "bar_panel" && (args as { open: boolean }).open)).toHaveLength(1);
});

test("at a bar scale of 110 %, the panel sits 41 px down", async () => {
  fake.pct = 110;
  await renderBar();
  fireEvent.click(clock());
  expect(screen.getByRole("dialog", { name: "Date et heure" }).style.top).toBe("41px");
});
```

- [ ] **Step 2: Run them, expect FAIL** (the clock is no button)

Run: `pnpm --filter @berth/app exec vitest run src/views/bar/Clock.test.tsx`

- [ ] **Step 3: Implement** `BarMenu` + `Clock` + `BarWindow` + the `bar.css` rule, and add the spec line.

- [ ] **Step 4: Run the file, expect PASS; then the full gate:** `pnpm -r test`, `pnpm -r exec tsc --noEmit`, `pnpm exec eslint .`, `pnpm format:check`, `pnpm exec typedoc` — all green.

- [ ] **Step 5: Commit**

```bash
git add apps/berth/src/views/bar docs/superpowers/specs/2026-12-06-berth-shell-design.md
git commit -m "feat: open the clock panel from the bar's date and time"
```

- [ ] **Step 6: Windows check** — the panel in the real shell is checked by the owner on the next release build (no MSVC here); note it in the pull request.
