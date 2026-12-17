// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { PANEL_WIDTH } from "./control/ControlCenter";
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
});
afterEach(() => {
  cleanup();
  window.history.replaceState(null, "", "/");
});

const button = () => screen.getByRole("button", { name: "Centre de contrôle : volume 65 %, réseau par câble" });

test("the status group is one button that opens and closes the control center", async () => {
  await renderBar();
  const group = screen.getByRole("group", { name: "État du système" });
  expect(group.querySelectorAll("button")).toHaveLength(1);
  expect(button().getAttribute("aria-haspopup")).toBe("dialog");
  expect(button().getAttribute("aria-expanded")).toBe("false");

  fireEvent.click(button(), { detail: 1 });
  const anchorX = window.innerWidth - 8 - PANEL_WIDTH;
  expect(panelCalls(invoke)).toEqual([["open_panel", { monitor: MONITOR, target: { kind: "control" }, anchorX, focusFirst: false }]]);
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "control" })) }));
  expect(button().getAttribute("aria-expanded")).toBe("true");

  fireEvent.pointerDown(button());
  fireEvent.click(button(), { detail: 1 });
  expect(panelCalls(invoke).at(-1)).toEqual(["close_panel", { choice: "dismiss" }]);
});

test("↓ opens it from the keyboard, its first control focused", async () => {
  await renderBar();
  fireEvent.keyDown(button(), { key: "ArrowDown" });
  expect(panelCalls(invoke)).toEqual([["open_panel", expect.objectContaining({ target: { kind: "control" }, focusFirst: true })]]);
});

test("the pictograms follow the readouts; no battery, no battery pictogram", async () => {
  fake.bar = { ...fake.bar, status: { ...CONTROL_STATUS, volume: { percent: 0, muted: true }, network: { kind: "wifi", bars: 2 } } };
  await renderBar();
  const group = screen.getByRole("group", { name: "État du système" });
  expect(group.querySelector('[data-icon="muted"]')).not.toBeNull();
  expect(group.querySelector('[data-icon="wifi"]')).not.toBeNull();
  expect(group.querySelector('[data-icon="battery"]')).toBeNull();
  cleanup();
  fake.bar = { ...fake.bar, status: { ...CONTROL_STATUS, battery: { percent: 80, charging: false, filling: false, minutesLeft: null } } };
  await renderBar();
  expect(screen.getByRole("button", { name: /, batterie 80 %$/ }).querySelector('[data-icon="battery"]')).not.toBeNull();
});

test("a plugged-in charger puts a coral bolt on the battery, cut out of it", async () => {
  const battery = () => screen.getByRole("group", { name: "État du système" }).querySelector('[data-icon="battery"]');
  fake.bar = { ...fake.bar, status: { ...CONTROL_STATUS, battery: { percent: 80, charging: false, filling: false, minutesLeft: null } } };
  await renderBar();
  expect(battery()?.querySelector('[data-part="bolt"]')).toBeNull();
  expect(battery()?.querySelector("mask")).toBeNull();
  cleanup();
  fake.bar = { ...fake.bar, status: { ...CONTROL_STATUS, battery: { percent: 80, charging: true, filling: true, minutesLeft: null } } };
  await renderBar();
  expect(screen.getByRole("button", { name: /, batterie 80 %, branchée$/ })).toBeTruthy();
  const bolt = battery()?.querySelector('[data-part="bolt"]');
  expect(bolt?.getAttribute("fill")).toBe("var(--at-coral)");
  // The battery is drawn through the mask, the bolt over it.
  const mask = battery()?.querySelector("mask");
  const masked = battery()?.querySelector(`[mask="url(#${mask?.id})"]`);
  expect(masked?.querySelector('[data-part="body"]')).not.toBeNull();
  expect(masked?.contains(bolt ?? null)).toBe(false);
});

test("the speaker follows the volume level, from no wave to three", async () => {
  const levels: string[] = [];
  for (const percent of [0, 20, 50, 90]) {
    fake.bar = { ...fake.bar, status: { ...CONTROL_STATUS, volume: { percent, muted: false } } };
    await renderBar();
    const speaker = screen.getByRole("group", { name: "État du système" }).querySelector('[data-icon="volume"]');
    levels.push(`${speaker?.getAttribute("data-level")}:${speaker?.querySelectorAll('[data-part="wave"]').length}`);
    cleanup();
  }
  expect(levels).toEqual(["silent:0", "low:1", "medium:2", "high:3"]);
});

test("the pictograms cover whole device pixels: at 125 % with the bar at 110 %, 22 of them", async () => {
  Object.defineProperty(window, "devicePixelRatio", { configurable: true, value: 1.25 });
  fake.pct = 110;
  try {
    await renderBar();
    const icons = screen.getByRole("group", { name: "État du système" }).querySelectorAll("svg");
    expect(icons.length).toBeGreaterThan(0);
    for (const icon of icons) {
      expect(icon.getAttribute("viewBox")).toBe("0 0 22 22");
      // 22 device pixels over 1.25 × 1.1 device pixels per CSS pixel of the zoomed bar.
      expect(Number(icon.getAttribute("width"))).toBeCloseTo(22 / 1.375, 6);
    }
  } finally {
    Object.defineProperty(window, "devicePixelRatio", { configurable: true, value: 1 });
  }
});
