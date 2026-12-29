// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { PanelTarget } from "../../lib/snapshot";
import { fake, MONITOR, panelCalls, renderBar, resetFake, snapshotOf, START_MENU, TRAY, withPanel } from "./testing";
import { PANEL_WALK_EVENT } from "./useBarPanel";

type Handler = (event: { payload: unknown }) => void;
let pushSnapshot: Handler | undefined;
/** The bar window's own listeners, by event name. */
const windowEvents = new Map<string, Handler>();
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (_name: string, handler: Handler) => {
    pushSnapshot = handler;
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({
    listen: (name: string, handler: Handler) => {
      windowEvents.set(name, handler);
      return Promise.resolve(() => undefined);
    },
  }),
}));

beforeEach(() => {
  resetFake(invoke);
  windowEvents.clear();
  fake.bar = { ...fake.bar, tray: TRAY };
});
afterEach(cleanup);

/** The `open_panel` call for `target` from the keyboard, at `anchorX`. */
const opened = (target: PanelTarget, anchorX: number, focusFirst = true) => ["open_panel", { monitor: MONITOR, target, anchorX, focusFirst }];

test("Enter, Space and ↓ on a menu button open its panel with the first item focused", async () => {
  await renderBar();
  const berth = screen.getByRole("button", { name: "Menu Berth" });
  // Enter and Space reach a button as a click without a pointer position: detail 0.
  fireEvent.click(berth, { detail: 0 });
  fireEvent.keyDown(berth, { key: "ArrowDown" });
  fireEvent.keyDown(berth, { key: "ArrowUp" });
  fireEvent.click(berth, { detail: 1 });
  expect(panelCalls(invoke)).toEqual([opened({ kind: "berthMenu" }, 8), opened({ kind: "berthMenu" }, 8), opened({ kind: "berthMenu" }, 8, false)]);
});

test("↓ opens the control center, the clock panel and the tray list too; an empty tray opens nothing", async () => {
  await renderBar();
  fireEvent.keyDown(screen.getByRole("button", { name: /^Centre de contrôle/ }), { key: "ArrowDown" });
  fireEvent.keyDown(screen.getByRole("button", { name: /\d\d:\d\d/ }), { key: "ArrowDown" });
  fireEvent.keyDown(screen.getByRole("button", { name: /^Icônes masquées/ }), { key: "ArrowDown" });
  expect(panelCalls(invoke).map((call) => (call[1] as { target: PanelTarget }).target.kind)).toEqual(["control", "clock", "tray"]);
  expect(panelCalls(invoke).every((call) => (call[1] as { focusFirst: boolean }).focusFirst)).toBe(true);
  cleanup();
  invoke.mockClear();
  fake.bar = { ...fake.bar, tray: { pinned: [...TRAY.pinned, ...TRAY.hidden], hidden: [] } };
  await renderBar();
  fireEvent.keyDown(screen.getByRole("button", { name: /^Icônes masquées/ }), { key: "ArrowDown" });
  fireEvent.click(screen.getByRole("button", { name: /^Icônes masquées/ }), { detail: 0 });
  expect(panelCalls(invoke)).toEqual([]);
});

/** Rust relays ← or → from the panel to this bar. */
const walk = (target: PanelTarget, step: 1 | -1) => act(() => windowEvents.get(PANEL_WALK_EVENT)?.({ payload: { target, step } }));

test("← and → from the panel open the neighbouring menu at its button, wrapping", async () => {
  await renderBar();
  act(() => pushSnapshot?.({ payload: snapshotOf(withPanel({ kind: "berthMenu" })) }));
  walk({ kind: "berthMenu" }, 1);
  walk({ kind: "berthMenu" }, -1);
  walk({ kind: "help" }, 1);
  walk({ kind: "appMenu", index: 0 }, 1);
  expect(panelCalls(invoke).map((call) => (call[1] as { target: PanelTarget }).target)).toEqual([
    { kind: "appMenu", index: 0 },
    { kind: "help" },
    { kind: "berthMenu" },
    { kind: "windowMenu" },
  ]);
  expect(panelCalls(invoke).every((call) => (call[1] as { focusFirst: boolean }).focusFirst)).toBe(true);
});

test.each([
  ["the desktop", null],
  ["the Start menu", START_MENU],
])("on %s the Berth menu has no neighbour, and the right side's panels walk nowhere", async (_front, app) => {
  fake.bar = { ...fake.bar, app };
  await renderBar();
  walk({ kind: "berthMenu" }, 1);
  walk({ kind: "clock" }, -1);
  walk({ kind: "tray" }, 1);
  expect(panelCalls(invoke)).toEqual([]);
});
