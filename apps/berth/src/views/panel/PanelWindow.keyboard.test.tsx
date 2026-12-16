// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { AppWindowItem } from "../../lib/ipc";
import { CONTROL_BRIGHTNESS, CONTROL_STATUS, fake, resetFake, sentBy, snapshotOf, TRAY } from "../bar/testing";
import { animationEnd, listeners, publish, renderPanel, type Handler } from "./testing";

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
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

beforeEach(() => {
  resetFake(invoke);
  fake.bar = { ...fake.bar, status: CONTROL_STATUS, brightness: CONTROL_BRIGHTNESS };
  listeners.clear();
  vi.useFakeTimers({ now: new Date(2026, 11, 6, 14, 32, 10), toFake: ["Date"] });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

/** The panel's `close_panel` and `walk_panel` calls so far. */
const moves = () => sentBy(invoke).filter((call) => call[0] === "close_panel" || call[0] === "walk_panel");

test("arrows move within a menu; ← and → ask the bar for the neighbouring menu", async () => {
  await renderPanel({ kind: "berthMenu" }, true);
  const menu = screen.getByRole("menu");
  expect(document.activeElement?.textContent).toBe("À propos de Berth");
  fireEvent.keyDown(menu, { key: "ArrowDown" });
  expect(document.activeElement?.textContent).toBe("Réglages de Berth…");
  fireEvent.keyDown(menu, { key: "ArrowUp" });
  fireEvent.keyDown(menu, { key: "ArrowUp" });
  expect(document.activeElement?.textContent).toBe("Quitter Berth");
  fireEvent.keyDown(menu, { key: "ArrowRight" });
  fireEvent.keyDown(menu, { key: "ArrowLeft" });
  expect(moves()).toEqual([
    ["walk_panel", { step: 1 }],
    ["walk_panel", { step: -1 }],
  ]);
});

test("a pointer opening focuses the menu itself, not its first item", async () => {
  await renderPanel({ kind: "berthMenu" });
  expect(document.activeElement).toBe(screen.getByRole("menu"));
});

test("Escape closes the menu, dismissed; so does Tab", async () => {
  for (const key of ["Escape", "Tab"]) {
    await renderPanel({ kind: "berthMenu" });
    fireEvent.keyDown(screen.getByRole("menu"), { key });
    expect(screen.queryByRole("menu")).toBeNull();
    expect(moves().at(-1)).toEqual(["close_panel", { choice: "dismiss", count: expect.any(Number) }]);
    cleanup();
  }
});

test("« Fenêtre » from the keyboard focuses the first window once the list arrives", async () => {
  fake.windows = [{ id: 4, title: "notes.txt - Bloc-notes", current: true }];
  let resolve: (list: AppWindowItem[]) => void = () => undefined;
  fake.windowsReply = () => new Promise((done) => (resolve = done));
  await renderPanel({ kind: "windowMenu" }, true);
  const menu = screen.getByRole("menu");
  expect(document.activeElement).toBe(menu);
  await act(async () => resolve(fake.windows));
  expect(document.activeElement?.textContent).toBe("notes.txt - Bloc-notes");
  fireEvent.keyDown(menu, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(moves()).toEqual([["close_panel", { choice: "dismiss", count: expect.any(Number) }]]);
});

test("Escape closes « Fenêtre » while its list is still loading", async () => {
  fake.windowsReply = () => new Promise(() => undefined);
  await renderPanel({ kind: "windowMenu" }, true);
  expect(document.activeElement).toBe(screen.getByRole("menu"));
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(moves().at(-1)).toEqual(["close_panel", { choice: "dismiss", count: expect.any(Number) }]);
});

test("« Aucune fenêtre » takes the focus from the keyboard and Escape still closes", async () => {
  await renderPanel({ kind: "windowMenu" }, true);
  await screen.findByText("Aucune fenêtre");
  expect(document.activeElement?.textContent).toBe("Aucune fenêtre");
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
});

test("a disabled item is reached by the arrows and does nothing on Enter", async () => {
  fake.binEmpty = true;
  await renderPanel({ kind: "berthMenu" }, true);
  const menu = screen.getByRole("menu");
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("recycle_bin_is_empty"));
  for (let i = 0; i < 4; i++) fireEvent.keyDown(menu, { key: "ArrowDown" });
  expect(document.activeElement?.textContent).toBe("Vider la Corbeille…");
  expect(document.activeElement?.getAttribute("aria-disabled")).toBe("true");
  fireEvent.keyDown(menu, { key: "Enter" });
  expect(invoke).not.toHaveBeenCalledWith("session_action", { action: "emptyRecycleBin" });
  expect(screen.getByRole("menu")).toBeTruthy();
});

test("the clock panel from the keyboard starts on « Mois précédent »; Escape closes it", async () => {
  await renderPanel({ kind: "clock" }, true);
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Mois précédent" }));
  fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Escape" });
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(moves()).toEqual([["close_panel", { choice: "dismiss", count: expect.any(Number) }]]);
});

test("the control center from the keyboard focuses its first control; Escape closes it", async () => {
  await renderPanel({ kind: "control" }, true);
  const dialog = screen.getByRole("dialog", { name: "Centre de contrôle" });
  expect(dialog.contains(document.activeElement)).toBe(true);
  expect(document.activeElement).not.toBe(dialog);
  fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Escape" });
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(moves()).toEqual([["close_panel", { choice: "dismiss", count: expect.any(Number) }]]);
});

test("a Settings page opened from the control center closes the panel without giving the foreground back", async () => {
  for (const name of ["Mélangeur de volume", "Réseau"]) {
    await renderPanel({ kind: "control" });
    invoke.mockClear();
    fireEvent.click(screen.getByRole("button", { name: new RegExp(`^${name}`) }));
    expect(sentBy(invoke).filter((call) => call[0] !== "show_panel")).toEqual([
      ["open_system_page", expect.anything()],
      ["close_panel", { choice: "page", count: expect.any(Number) }],
    ]);
    expect(screen.queryByRole("dialog")).toBeNull();
    cleanup();
  }
});

test("Escape plays the exit: the menu leaves the accessibility tree at once and the card stays until its exit ends", async () => {
  await renderPanel({ kind: "berthMenu" });
  await waitFor(() => expect(document.documentElement.dataset.motion).toBe("full"));
  act(() => listeners.get("berth://popup-shown")?.({ payload: { x: 20, y: 0 } }));
  fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(moves().at(-1)).toEqual(["close_panel", { choice: "dismiss", count: expect.any(Number) }]);
  const card = document.querySelector(".berth-panel");
  expect(card).not.toBeNull();
  animationEnd(card as Element, "berth-pop-out");
  expect(document.querySelector(".berth-panel")).toBeNull();
});

test("under none Escape takes the panel off at once", async () => {
  await renderPanel({ kind: "berthMenu" });
  const snapshot = snapshotOf(fake.bar);
  publish({ ...snapshot, settings: { ...snapshot.settings, motion: "none" } });
  await waitFor(() => expect(document.documentElement.dataset.motion).toBe("none"));
  act(() => listeners.get("berth://popup-shown")?.({ payload: { x: 20, y: 0 } }));
  fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });
  expect(document.querySelector(".berth-panel")).toBeNull();
  expect(moves().at(-1)).toEqual(["close_panel", { choice: "dismiss", count: expect.any(Number) }]);
});

test("the tray list plays its exit too and is taken off when it ends", async () => {
  fake.bar = { ...fake.bar, tray: TRAY };
  await renderPanel({ kind: "tray" });
  act(() => listeners.get("berth://popup-shown")?.({ payload: { x: 20, y: 0 } }));
  fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  const card = document.querySelector(".berth-tray-list > .berth-panel");
  expect(card).not.toBeNull();
  animationEnd(card as Element, "berth-pop-out");
  expect(document.querySelector(".berth-panel")).toBeNull();
});

test("a press during the exit closes nothing more and the exit still answers Rust", async () => {
  await renderPanel({ kind: "berthMenu" });
  await waitFor(() => expect(document.documentElement.dataset.motion).toBe("full"));
  act(() => listeners.get("berth://popup-shown")?.({ payload: { x: 20, y: 0 } }));
  fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });
  act(() => listeners.get("berth://popup-out")?.({ payload: 7 }));
  fireEvent.pointerDown(document.body);
  expect(moves().filter((call) => call[0] === "close_panel")).toHaveLength(1);
  animationEnd(document.querySelector(".berth-panel") as Element, "berth-pop-out");
  expect(sentBy(invoke)).toContainEqual(["popup_out_done", { token: 7 }]);
});
