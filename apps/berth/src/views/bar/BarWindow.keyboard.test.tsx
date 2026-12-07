// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { AppWindowItem } from "../../lib/ipc";
import { fake, openMenu, renderBar, resetFake, sentBy } from "./testing";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

beforeEach(() => resetFake(invoke));
afterEach(cleanup);

const sent = () => sentBy(invoke);

/** The `bar_panel` calls so far. */
const panelCalls = () => sent().filter((call) => call[0] === "bar_panel");

test("Escape closes the menu, a second click on its button too", async () => {
  await renderBar();
  const menu = await openMenu("Menu Berth");
  fireEvent.keyDown(menu, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  await openMenu("Menu Berth");
  fireEvent.click(screen.getByRole("button", { name: "Menu Berth" }));
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent().filter((call) => call[0] === "bar_panel")).toEqual([
    ["bar_panel", { open: true }],
    ["bar_panel", { open: false }],
    ["bar_panel", { open: true }],
    ["bar_panel", { open: false }],
  ]);
});

test("the window losing the keyboard closes the menu", async () => {
  await renderBar();
  await openMenu("Menu Berth");
  act(() => {
    window.dispatchEvent(new Event("blur"));
  });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(sent().at(-1)).toEqual(["bar_panel", { open: false }]);
});

test("arrows move within a menu, left and right move between menus", async () => {
  await renderBar();
  fireEvent.keyDown(screen.getByRole("button", { name: "Menu Berth" }), { key: "ArrowDown" });
  const menu = await screen.findByRole("menu");
  expect(document.activeElement?.textContent).toBe("À propos de Berth");
  fireEvent.keyDown(menu, { key: "ArrowDown" });
  expect(document.activeElement?.textContent).toBe("Réglages de Berth…");
  fireEvent.keyDown(menu, { key: "ArrowUp" });
  fireEvent.keyDown(menu, { key: "ArrowUp" });
  expect(document.activeElement?.textContent).toBe("Quitter Berth");
  fireEvent.keyDown(menu, { key: "ArrowRight" });
  expect(screen.getByRole("menu", { name: "Bloc-notes" })).toBeTruthy();
  expect(document.activeElement?.textContent).toBe("Réduire");
  fireEvent.keyDown(screen.getByRole("menu"), { key: "ArrowLeft" });
  fireEvent.keyDown(screen.getByRole("menu"), { key: "ArrowLeft" });
  expect(screen.getByRole("menu", { name: "Aide" })).toBeTruthy();
});

test("« Fenêtre » from the keyboard focuses the first window once the list arrives", async () => {
  fake.windows = [{ id: 4, title: "notes.txt - Bloc-notes", current: true }];
  let resolve: (list: AppWindowItem[]) => void = () => undefined;
  fake.windowsReply = () => new Promise((done) => (resolve = done));
  await renderBar();
  fireEvent.keyDown(screen.getByRole("button", { name: "Fenêtre" }), { key: "ArrowDown" });
  const menu = await screen.findByRole("menu");
  expect(document.activeElement).toBe(menu);
  await act(async () => resolve(fake.windows));
  expect(document.activeElement?.textContent).toBe("notes.txt - Bloc-notes");
  fireEvent.keyDown(menu, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(panelCalls()).toEqual([
    ["bar_panel", { open: true }],
    ["bar_panel", { open: false }],
  ]);
});

test("Escape closes « Fenêtre » while its list is still loading", async () => {
  fake.windowsReply = () => new Promise(() => undefined);
  await renderBar();
  fireEvent.keyDown(screen.getByRole("button", { name: "Fenêtre" }), { key: "ArrowDown" });
  const menu = await screen.findByRole("menu");
  expect(document.activeElement).toBe(menu);
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(panelCalls().at(-1)).toEqual(["bar_panel", { open: false }]);
});

test("« Aucune fenêtre » takes the focus from the keyboard and Escape still closes", async () => {
  await renderBar();
  fireEvent.keyDown(screen.getByRole("button", { name: "Fenêtre" }), { key: "ArrowDown" });
  await screen.findByText("Aucune fenêtre");
  expect(document.activeElement?.textContent).toBe("Aucune fenêtre");
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(screen.queryByRole("menu")).toBeNull();
});

test("a disabled item is reached by the arrows and does nothing on Enter", async () => {
  fake.binEmpty = true;
  await renderBar();
  fireEvent.keyDown(screen.getByRole("button", { name: "Menu Berth" }), { key: "ArrowDown" });
  const menu = await screen.findByRole("menu");
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("recycle_bin_is_empty"));
  for (let i = 0; i < 3; i++) fireEvent.keyDown(menu, { key: "ArrowDown" });
  expect(document.activeElement?.textContent).toBe("Vider la Corbeille…");
  expect(document.activeElement?.getAttribute("aria-disabled")).toBe("true");
  fireEvent.keyDown(menu, { key: "Enter" });
  expect(invoke).not.toHaveBeenCalledWith("session_action", { action: "emptyRecycleBin" });
  expect(screen.getByRole("menu")).toBeTruthy();
});

test("Tab closes the menu", async () => {
  await renderBar();
  const menu = await openMenu("Menu Berth");
  fireEvent.keyDown(menu, { key: "Tab" });
  expect(screen.queryByRole("menu")).toBeNull();
  expect(panelCalls().at(-1)).toEqual(["bar_panel", { open: false }]);
});
