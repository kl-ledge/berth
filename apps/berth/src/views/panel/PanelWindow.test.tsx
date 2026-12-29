// @vitest-environment jsdom
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { AppWindowItem } from "../../lib/ipc";
import { glassRadius } from "../../lib/surface";
import { CONTROL_BRIGHTNESS, CONTROL_STATUS, fake, MONITOR, resetFake, sentBy, snapshotOf, START_MENU, TRAY } from "../bar/testing";
import { animationEnd, listeners, openingOf, publish, renderPanel, reopen, stubCardSize, type Handler } from "./testing";

/** The panel window's own listeners (its glass), by event name. */
const windowEvents = new Map<string, Handler>();
const invoke = vi.fn();

// React only listens for `animationend` where the browser has an AnimationEvent; jsdom has none.
vi.hoisted(() => {
  Object.assign(window, { AnimationEvent: class AnimationEvent extends Event {} });
});

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, handler: Handler) => {
    listeners.set(name, handler);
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

import panelCss from "./panel.css?inline";
import { PanelWindow } from "./PanelWindow";

let restore: () => void = () => undefined;

beforeEach(() => {
  resetFake(invoke);
  fake.bar = { ...fake.bar, status: CONTROL_STATUS, brightness: CONTROL_BRIGHTNESS, tray: TRAY };
  listeners.clear();
  windowEvents.clear();
  delete document.documentElement.dataset.surface;
  restore = stubCardSize(308, 412);
});
afterEach(() => {
  restore();
  cleanup();
});

const shows = () => sentBy(invoke).filter((call) => call[0] === "show_panel");

test("a clock opening draws the clock panel in the snapshot's surface and asks to be shown at its card's size", async () => {
  const { opening } = await renderPanel({ kind: "clock" });
  expect(screen.getByRole("dialog", { name: "Date et heure" })).toBeTruthy();
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("opaque"));
  await waitFor(() => expect(shows()).toEqual([["show_panel", { count: opening.count, size: { width: 308, height: 412 } }]]));
});

test("a later opening replaces the panel and is shown under its own count", async () => {
  await renderPanel({ kind: "clock" });
  await waitFor(() => expect(shows()).toHaveLength(1));
  const next = reopen({ kind: "control" });
  expect(screen.getByRole("dialog", { name: "Centre de contrôle" })).toBeTruthy();
  expect(screen.queryByRole("dialog", { name: "Date et heure" })).toBeNull();
  await waitFor(() => expect(shows().at(-1)).toEqual(["show_panel", { count: next.count, size: { width: 308, height: 412 } }]));
});

test("an opening that is no panel opening is ignored", async () => {
  await renderPanel({ kind: "clock" });
  act(() => listeners.get("berth://panel")?.({ payload: { target: { kind: "nope" }, count: 99 } }));
  expect(screen.getByRole("dialog", { name: "Date et heure" })).toBeTruthy();
});

test("« Fenêtre » is shown once its window list has arrived, at the list's size", async () => {
  let resolve: (list: AppWindowItem[]) => void = () => undefined;
  fake.windowsReply = () => new Promise((done) => (resolve = done));
  await renderPanel({ kind: "windowMenu" });
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("app_windows"));
  expect(shows()).toEqual([]);
  await act(async () => resolve([{ id: 4, title: "notes.txt - Bloc-notes", current: true }]));
  await waitFor(() => expect(shows()).toHaveLength(1));
});

test("the control center drives the brightness of the panel's own monitor", async () => {
  fake.bar = { ...fake.bar, brightness: [{ monitor: MONITOR, brightness: { kind: "level", percent: 42 } }, ...CONTROL_BRIGHTNESS] };
  await renderPanel({ kind: "control" });
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "Luminosité" }).value).toBe("42");
  cleanup();
  // Without an entry for its monitor, the brightness is still being read.
  fake.bar = { ...fake.bar, brightness: CONTROL_BRIGHTNESS };
  await renderPanel({ kind: "control" });
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "Luminosité" }).disabled).toBe(true);
  expect(screen.getByText("Lecture…")).toBeTruthy();
});

test.each([
  ["appMenu", "without an application", { kind: "appMenu", index: 0 }, null],
  ["appMenu", "on the Start menu", { kind: "appMenu", index: 0 }, START_MENU],
  ["windowMenu", "on the Start menu", { kind: "windowMenu" }, START_MENU],
  ["help", "on the Start menu", { kind: "help" }, START_MENU],
] as const)("%s left %s closes the panel, its own opening only", async (_menu, _front, target, app) => {
  const { opening } = await renderPanel(target);
  publish(snapshotOf({ ...fake.bar, app }));
  await waitFor(() => expect(sentBy(invoke)).toContainEqual(["close_panel", { choice: "dismiss", count: opening.count }]));
  expect(screen.queryByRole("menu")).toBeNull();
});

test("the tray list closes once its last hidden icon is pinned", async () => {
  const { opening } = await renderPanel({ kind: "tray" });
  publish(snapshotOf({ ...fake.bar, tray: { pinned: [...TRAY.pinned, ...TRAY.hidden], hidden: [] } }));
  await waitFor(() => expect(sentBy(invoke)).toContainEqual(["close_panel", { choice: "dismiss", count: opening.count }]));
  expect(screen.queryByRole("menu")).toBeNull();
});

test("a panel Rust closed is taken off the view: the clock stops, nothing more is sent for it", async () => {
  const { opening } = await renderPanel({ kind: "clock" });
  await waitFor(() => expect(shows()).toHaveLength(1));
  act(() => listeners.get("berth://panel-closed")?.({ payload: opening.count }));
  expect(screen.queryByRole("dialog", { name: "Date et heure" })).toBeNull();
  expect(document.querySelector(".berth-panel")).toBeNull();
  // An application menu gone stale while closed sends no close of its own.
  const menu = reopen({ kind: "appMenu", index: 0 });
  act(() => listeners.get("berth://panel-closed")?.({ payload: menu.count }));
  publish(snapshotOf({ ...fake.bar, app: null }));
  expect(sentBy(invoke).filter((call) => call[0] === "close_panel")).toEqual([]);
  // The next opening draws again.
  reopen({ kind: "clock" });
  expect(screen.getByRole("dialog", { name: "Date et heure" })).toBeTruthy();
});

test("the first opening may come before any snapshot: the view waits for it", async () => {
  invoke.mockImplementation((name: string) => (name === "get_snapshot" ? new Promise(() => undefined) : Promise.resolve(undefined)));
  render(<PanelWindow opening={openingOf({ kind: "clock" })} />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("get_snapshot"));
  expect(document.querySelector(".berth-panel")).toBeNull();
  expect(shows()).toEqual([]);
});

const glassOf = (container: HTMLElement) => container.querySelector(".berth-panel")?.closest("[data-glass]")?.getAttribute("data-glass");

test("the card is see-through only once Rust says the window's glass is on", async () => {
  const { container } = await renderPanel({ kind: "berthMenu" });
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("popup_glass"));
  expect(glassOf(container)).toBeUndefined();
  act(() => windowEvents.get("popup-glass")?.({ payload: true }));
  expect(glassOf(container)).toBe("on");
  act(() => windowEvents.get("popup-glass")?.({ payload: false }));
  expect(glassOf(container)).toBeUndefined();
});

test("under glass the card sits at the window's corner, otherwise 8 px in for its shadow", async () => {
  const style = document.createElement("style");
  style.textContent = panelCss;
  document.head.append(style);
  try {
    for (const target of [{ kind: "clock" }, { kind: "berthMenu" }] as const) {
      const { container } = await renderPanel(target);
      const card = container.querySelector(".berth-panel") as HTMLElement;
      expect(getComputedStyle(card).left).toBe("8px");
      expect(getComputedStyle(card).top).toBe("0px");
      act(() => windowEvents.get("popup-glass")?.({ payload: true }));
      expect(getComputedStyle(card).left).toBe("0px");
      // DWM rounds the window at 8 px: the card takes `glassRadius(100)`.
      expect(getComputedStyle(card).borderRadius).toBe(glassRadius(100));
      cleanup();
    }
  } finally {
    style.remove();
  }
});

test("every panel wears the panel material and follows a surface change while it stays open", async () => {
  await renderPanel({ kind: "berthMenu" });
  for (const target of [{ kind: "berthMenu" }, { kind: "tray" }, { kind: "control" }, { kind: "clock" }] as const) {
    reopen(target);
    const card = document.querySelector(".berth-panel") as HTMLElement;
    for (const surface of ["translucent", "opaque"]) {
      const snapshot = snapshotOf(fake.bar);
      publish({ ...snapshot, settings: { ...snapshot.settings, surface } });
      await waitFor(() => expect(document.documentElement.dataset.surface).toBe(surface));
      expect(document.querySelector(".berth-panel")).toBe(card);
    }
  }
});

test("a panel Rust closed during its exit stays until the exit ends", async () => {
  const { opening } = await renderPanel({ kind: "clock" });
  await waitFor(() => expect(shows()).toHaveLength(1));
  act(() => listeners.get("berth://popup-shown")?.({ payload: { x: 20, y: 0 } }));
  act(() => listeners.get("berth://popup-out")?.({ payload: 5 }));
  act(() => listeners.get("berth://panel-closed")?.({ payload: opening.count }));
  expect(document.querySelector(".berth-panel")).not.toBeNull();
  expect(screen.queryByRole("dialog")).toBeNull();
  animationEnd(document.querySelector(".berth-panel") as Element, "berth-pop-out");
  expect(document.querySelector(".berth-panel")).toBeNull();
  expect(sentBy(invoke)).toContainEqual(["popup_out_done", { token: 5 }]);
});

test("a later size is measured without the entrance's transform", async () => {
  let report: ResizeObserverCallback = () => undefined;
  const Real = globalThis.ResizeObserver;
  globalThis.ResizeObserver = class {
    constructor(callback: ResizeObserverCallback) {
      report = callback;
    }
    observe() {}
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver;
  try {
    const { opening } = await renderPanel({ kind: "control" });
    await waitFor(() => expect(shows()).toHaveLength(1));
    act(() => listeners.get("berth://popup-shown")?.({ payload: { x: 20, y: 0 } }));
    // The entrance scales the card: its box reads smaller than the card's layout.
    restore();
    restore = stubCardSize(293, 391);
    const entry = { borderBoxSize: [{ inlineSize: 308, blockSize: 440.2 }] } as unknown as ResizeObserverEntry;
    act(() => report([entry], {} as ResizeObserver));
    expect(shows().at(-1)).toEqual(["show_panel", { count: opening.count, size: { width: 308, height: 441 } }]);
  } finally {
    globalThis.ResizeObserver = Real;
  }
});
