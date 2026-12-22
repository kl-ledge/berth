// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { AppWindowItem } from "../../lib/ipc";
import type { DockItemView } from "../../lib/snapshot";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

import { DockBackgroundMenu, DockMenu } from "./DockMenu";

type DockApp = Extract<DockItemView, { kind: "app" }>;

const TERMINAL: DockApp = {
  kind: "app",
  key: "aumid:terminal",
  name: "Terminal",
  iconId: null,
  pinned: false,
  running: true,
  active: true,
  separatorAfter: false,
  files: false,
  attention: false,
  prompt: false,
};
const NOTEPAD: DockApp = {
  kind: "app",
  key: "exe:notepad",
  name: "Bloc-notes",
  iconId: null,
  pinned: true,
  running: false,
  active: false,
  separatorAfter: false,
  files: false,
  attention: false,
  prompt: false,
};
const WINDOWS: AppWindowItem[] = [
  { id: 1, title: "PowerShell", current: true },
  { id: 2, title: "Ubuntu", current: false },
];

let windows: AppWindowItem[] = WINDOWS;

beforeEach(() => {
  windows = WINDOWS;
  invoke.mockReset();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "dock_windows" ? windows : undefined));
});

afterEach(cleanup);

/** The commands sent so far, with their arguments, without the window list. */
const sent = () => invoke.mock.calls.filter((call) => call[0] !== "dock_windows");

/** Renders the menu of `app`, open where `on` says (its own screen by default), and waits until it says it is ready. */
async function renderMenu(app: DockApp, pinnedFollows = false, on: { monitor: string | null; open: boolean } = { monitor: null, open: app.running }) {
  const onReady = vi.fn();
  render(<DockMenu app={app} monitor={on.monitor} open={on.open} pinnedFollows={pinnedFollows} onReady={onReady} />);
  await waitFor(() => expect(onReady).toHaveBeenCalledTimes(1));
  return onReady;
}

/** The names of the menu's rows, top to bottom. */
const rows = () => Array.from(document.querySelectorAll('[role^="menuitem"]'), (row) => row.textContent);

test("dock menu lists the app's windows and its actions", async () => {
  await renderMenu(TERMINAL);
  expect(invoke).toHaveBeenCalledWith("dock_windows", { key: TERMINAL.key, monitor: null });
  const menu = screen.getByRole("menu", { name: "Terminal" });
  expect(menu.textContent?.startsWith("Terminal")).toBe(true);
  expect(rows()).toEqual(["PowerShell", "Ubuntu", "Nouvelle fenêtre", "Garder dans le dock", "Fermer"]);
  expect(screen.getByRole("menuitemradio", { name: "PowerShell" }).getAttribute("aria-checked")).toBe("true");
  expect(screen.getByRole("menuitemradio", { name: "Ubuntu" }).getAttribute("aria-checked")).toBe("false");
  // The first row takes the focus, for the keyboard.
  expect(document.activeElement).toBe(screen.getByRole("menuitemradio", { name: "PowerShell" }));

  fireEvent.click(screen.getByRole("menuitemradio", { name: "Ubuntu" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Nouvelle fenêtre" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Fermer" }));
  expect(sent()).toEqual([
    ["dock_activate_window", { id: 2 }],
    ["close_menu"],
    ["dock_click", { key: TERMINAL.key, newInstance: true, monitor: null }],
    ["close_menu"],
    ["dock_close", { key: TERMINAL.key, monitor: null }],
    ["close_menu"],
  ]);
});

test("a running unpinned app offers Garder dans le dock, a pinned one Désépingler du dock", async () => {
  await renderMenu(TERMINAL);
  // Only a pinned app may have a separator after it.
  expect(screen.queryByRole("menuitem", { name: /séparateur/ })).toBeNull();
  fireEvent.click(screen.getByRole("menuitem", { name: "Garder dans le dock" }));
  expect(sent()).toEqual([["dock_pin", { key: TERMINAL.key, pinned: true }], ["close_menu"]]);
  cleanup();
  invoke.mockClear();

  // Nothing pinned follows: adding a separator would be dropped, so the row is hidden.
  await renderMenu(NOTEPAD);
  expect(screen.queryByRole("menuitem", { name: /séparateur/ })).toBeNull();
  expect(rows()).toEqual(["Nouvelle fenêtre", "Désépingler du dock"]);
  cleanup();
  invoke.mockClear();

  await renderMenu(NOTEPAD, true);
  expect(rows()).toEqual(["Nouvelle fenêtre", "Ajouter un séparateur après", "Désépingler du dock"]);
  fireEvent.click(screen.getByRole("menuitem", { name: "Ajouter un séparateur après" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Désépingler du dock" }));
  expect(sent()).toEqual([
    ["dock_separator", { key: NOTEPAD.key, on: true }],
    ["close_menu"],
    ["dock_pin", { key: NOTEPAD.key, pinned: false }],
    ["close_menu"],
  ]);
  cleanup();
  invoke.mockClear();

  await renderMenu({ ...NOTEPAD, separatorAfter: true });
  fireEvent.click(screen.getByRole("menuitem", { name: "Retirer le séparateur après" }));
  expect(sent()).toEqual([["dock_separator", { key: NOTEPAD.key, on: false }], ["close_menu"]]);
});

test("Fermer only when the app has windows", async () => {
  // A closed app is not asked for windows it cannot have.
  await renderMenu(NOTEPAD);
  expect(invoke).not.toHaveBeenCalledWith("dock_windows", expect.anything());
  expect(screen.queryByRole("menuitem", { name: "Fermer" })).toBeNull();
  cleanup();

  windows = [];
  await renderMenu(TERMINAL);
  expect(screen.queryByRole("menuitem", { name: "Fermer" })).toBeNull();
  expect(rows()).toEqual(["Nouvelle fenêtre", "Garder dans le dock"]);
});

test("a pinned app open on another screen lists its windows without « Fermer »", async () => {
  const on = { monitor: "B", open: true };
  await renderMenu(NOTEPAD, false, on);
  expect(invoke).toHaveBeenCalledWith("dock_windows", { key: NOTEPAD.key, monitor: "B" });
  expect(rows()).toEqual(["PowerShell", "Ubuntu", "Nouvelle fenêtre", "Désépingler du dock"]);
  fireEvent.click(screen.getByRole("menuitem", { name: "Nouvelle fenêtre" }));
  expect(sent()).toEqual([["dock_click", { key: NOTEPAD.key, newInstance: true, monitor: "B" }], ["close_menu"]]);
  cleanup();
  invoke.mockClear();

  await renderMenu({ ...NOTEPAD, running: true }, false, on);
  fireEvent.click(screen.getByRole("menuitem", { name: "Fermer" }));
  expect(sent()).toEqual([["dock_close", { key: NOTEPAD.key, monitor: "B" }], ["close_menu"]]);
});

test("a failed window list leaves the actions", async () => {
  const log = vi.spyOn(console, "error").mockImplementation(() => undefined);
  invoke.mockImplementation((name: string) => (name === "dock_windows" ? Promise.reject("boom") : Promise.resolve()));
  await renderMenu(TERMINAL);
  expect(rows()).toEqual(["Nouvelle fenêtre", "Garder dans le dock"]);
  expect(log).toHaveBeenCalledWith("dock_windows failed", "boom");
  log.mockRestore();
});

test("arrow keys move between rows, Escape closes", async () => {
  await renderMenu(TERMINAL);
  const first = screen.getByRole("menuitemradio", { name: "PowerShell" });
  fireEvent.keyDown(first, { key: "ArrowUp" });
  expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Fermer" }));
  fireEvent.keyDown(document.activeElement as Element, { key: "ArrowDown" });
  expect(document.activeElement).toBe(first);
  fireEvent.keyDown(first, { key: "ArrowDown" });
  fireEvent.keyDown(document.activeElement as Element, { key: "Enter" });
  expect(sent()).toEqual([["dock_activate_window", { id: 2 }], ["close_menu"]]);
  invoke.mockClear();
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(sent()).toEqual([["close_menu"]]);
});

test("the background menu opens the Dock settings page", () => {
  const onReady = vi.fn();
  render(<DockBackgroundMenu onReady={onReady} />);
  expect(onReady).toHaveBeenCalledTimes(1);
  const row = screen.getByRole("menuitem", { name: "Réglages du dock…" });
  expect(document.activeElement).toBe(row);
  fireEvent.click(row);
  expect(sent()).toEqual([["open_settings", { page: "dock" }], ["close_menu"]]);
});

test("the Files slot has no pin entry", async () => {
  await renderMenu({ ...NOTEPAD, files: true, pinned: true });
  expect(screen.getByRole("menuitem", { name: "Nouvelle fenêtre" })).toBeTruthy();
  expect(screen.queryByRole("menuitem", { name: "Désépingler du dock" })).toBeNull();
  expect(screen.queryByRole("menuitem", { name: "Garder dans le dock" })).toBeNull();
  cleanup();
  await renderMenu(NOTEPAD);
  expect(screen.getByRole("menuitem", { name: "Désépingler du dock" })).toBeTruthy();
});

test("the prompt's menu lists only its windows", async () => {
  windows = [{ id: 7, title: "Programme demande votre autorisation", current: false }];
  await renderMenu({ ...TERMINAL, name: "Programme demande votre autorisation", prompt: true, attention: true, active: false });
  expect(rows()).toEqual(["Programme demande votre autorisation"]);
  expect(document.querySelector('[role="separator"]')).toBeNull();
  fireEvent.click(screen.getByRole("menuitemradio", { name: "Programme demande votre autorisation" }));
  expect(sent()).toEqual([["dock_activate_window", { id: 7 }], ["close_menu"]]);
});
