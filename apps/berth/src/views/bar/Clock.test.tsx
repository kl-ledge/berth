// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { CLOCK_PANEL_WIDTH } from "./clock/ClockPanel";
import { formatBarDate, formatBarTime } from "./Clock";
import { CONTROL_BRIGHTNESS, CONTROL_STATUS, fake, MONITOR, panelCalls, renderBar, resetFake, snapshotOf, withPanel } from "./testing";

type Handler = (event: { payload: unknown }) => void;
let pushSnapshot: Handler | undefined;
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_name: string, handler: Handler) => {
    pushSnapshot = handler;
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

beforeEach(() => {
  resetFake(invoke);
  fake.bar = { ...fake.bar, status: CONTROL_STATUS, brightness: CONTROL_BRIGHTNESS };
  // Only the date is faked: findByRole keeps its real timers.
  vi.useFakeTimers({ now: new Date(2026, 11, 6, 14, 32, 10), toFake: ["Date"] });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  window.history.replaceState(null, "", "/");
});

const clock = () => screen.getByRole("button", { name: /14:32/ });

test("formats the date as « dim. 6 déc. »", () => {
  expect(formatBarDate(new Date(2026, 11, 6, 14, 32))).toBe("dim. 6 déc.");
  expect(formatBarDate(new Date(2027, 0, 1, 0, 0))).toBe("ven. 1 janv.");
});

test("formats the time on 24 hours with two digits", () => {
  expect(formatBarTime(new Date(2026, 11, 6, 14, 32))).toBe("14:32");
  expect(formatBarTime(new Date(2026, 11, 6, 9, 5))).toBe("09:05");
});

test("the date and time are one button that opens and closes the clock panel", async () => {
  await renderBar();
  expect(clock().textContent).toBe("dim. 6 déc.14:32");
  expect(clock().querySelector("time")?.getAttribute("datetime")).toBe("2026-12-06T14:32");
  expect(clock().getAttribute("aria-haspopup")).toBe("dialog");
  expect(clock().getAttribute("aria-expanded")).toBe("false");

  fireEvent.click(clock(), { detail: 1 });
  const anchorX = window.innerWidth - 8 - CLOCK_PANEL_WIDTH;
  expect(panelCalls(invoke)).toEqual([["open_panel", { monitor: MONITOR, target: { kind: "clock" }, anchorX, focusFirst: false }]]);
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "clock" })) }));
  expect(clock().getAttribute("aria-expanded")).toBe("true");

  fireEvent.pointerDown(clock());
  fireEvent.click(clock(), { detail: 1 });
  expect(panelCalls(invoke).at(-1)).toEqual(["close_panel", { choice: "dismiss" }]);
});

test("↓ opens it from the keyboard, its first control focused", async () => {
  await renderBar();
  fireEvent.keyDown(clock(), { key: "ArrowDown" });
  expect(panelCalls(invoke)).toEqual([
    ["open_panel", { monitor: MONITOR, target: { kind: "clock" }, anchorX: window.innerWidth - 8 - CLOCK_PANEL_WIDTH, focusFirst: true }],
  ]);
});

test("opening it while the control center is open replaces the control center", async () => {
  await renderBar();
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "control" })) }));
  fireEvent.pointerDown(clock());
  fireEvent.click(clock(), { detail: 1 });
  expect(panelCalls(invoke)).toEqual([["open_panel", expect.objectContaining({ target: { kind: "clock" } })]]);
});
