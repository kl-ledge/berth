// @vitest-environment jsdom
import { cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { PanelTarget } from "../../lib/snapshot";
import { fake, MONITOR, resetFake, sentBy } from "../bar/testing";
import { listeners, renderPanel, reopen, type Handler } from "./testing";

const invoke = vi.fn();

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
  listeners.clear();
});
afterEach(cleanup);

/** What the view sent, without its `show_panel` answers. */
const sent = () => sentBy(invoke).filter((call) => call[0] !== "show_panel");

/** The accessible names of the menu's items, in order. */
const items = (menu: HTMLElement) => Array.from(menu.querySelectorAll('[role^="menuitem"]')).map((item) => item.textContent);

const BERTH: PanelTarget = { kind: "berthMenu" };
const APP: PanelTarget = { kind: "appMenu", index: 0 };

/** Opens `target` in the panel, rendering it the first time. */
async function open(target: PanelTarget) {
  if (listeners.has("berth://panel")) reopen(target);
  else await renderPanel(target);
  return screen.findByRole("menu");
}

test("Berth menu lists Rechercher with Alt Espace, and no window switcher", async () => {
  const menu = await open(BERTH);
  expect(items(menu)).toEqual([
    "À propos de Berth",
    "Réglages de Berth…",
    "Ajouter un widget…",
    "RechercherAlt Espace",
    "Ouvrir la Corbeille",
    "Vider la Corbeille…",
    "VerrouillerWin L",
    "Mettre en veille",
    "Redémarrer…",
    "Éteindre…",
    "Quitter Berth",
  ]);
  expect(screen.getByRole("menuitem", { name: /Rechercher/ }).getAttribute("aria-keyshortcuts")).toBe("Alt+Space");
  expect(screen.queryByText("Changer de fenêtre")).toBeNull();
  fireEvent.click(screen.getByRole("menuitem", { name: "À propos de Berth" }));
  expect(invoke).toHaveBeenCalledWith("open_settings", { page: "about" });
});

test("Berth menu offers the update once it is downloaded, and installs it", async () => {
  for (const update of [{ state: "idle" }, { state: "checking" }, { state: "failed" }, { state: "downloading", version: "0.3.0" }] as const) {
    fake.update = update;
    await renderPanel(BERTH);
    expect(screen.queryByRole("menuitem", { name: /Mise à jour/ })).toBeNull();
    cleanup();
  }
  fake.update = { state: "ready", version: "0.3.0" };
  await renderPanel(BERTH);
  const menu = screen.getByRole("menu");
  expect(items(menu).slice(0, 5)).toEqual([
    "À propos de Berth",
    "Réglages de Berth…",
    "Ajouter un widget…",
    "Mise à jour prête0.3.0",
    "RechercherAlt Espace",
  ]);
  fireEvent.click(screen.getByRole("menuitem", { name: /Mise à jour prête/ }));
  expect(sent().slice(-2)).toEqual([["close_panel", { choice: "dismiss", count: expect.any(Number) }], ["install_update"]]);
  expect(screen.queryByRole("menu")).toBeNull();
});

test("each Berth menu entry closes the panel, then sends its intent", async () => {
  const cases: [string, string, unknown][] = [
    ["Ouvrir la Corbeille", "session_action", { action: "openRecycleBin" }],
    ["Verrouiller", "session_action", { action: "lock" }],
    ["Mettre en veille", "session_action", { action: "sleep" }],
    ["Redémarrer…", "session_action", { action: "restart" }],
    ["Éteindre…", "session_action", { action: "shutDown" }],
    ["Quitter Berth", "quit", undefined],
  ];
  for (const [label, command, args] of cases) {
    await open(BERTH);
    fireEvent.click(screen.getByRole("menuitem", { name: label }));
    expect(sent().slice(-2)).toEqual([
      ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
      args === undefined ? [command] : [command, args],
    ]);
    expect(screen.queryByRole("menu")).toBeNull();
  }
});

test("Réglages and Rechercher open before the panel gives the foreground back", async () => {
  for (const [label, call] of [
    ["Réglages de Berth…", ["open_settings", { page: undefined }]],
    ["À propos de Berth", ["open_settings", { page: "about" }]],
    ["Rechercher", ["open_search"]],
  ] as const) {
    await open(BERTH);
    invoke.mockClear();
    fireEvent.click(screen.getByRole("menuitem", { name: new RegExp(`^${label}`) }));
    await waitFor(() => expect(sent()).toHaveLength(2));
    expect(sent()).toEqual([call, ["close_panel", { choice: "dismiss", count: expect.any(Number) }]]);
    expect(screen.queryByRole("menu")).toBeNull();
  }
});

test("Ajouter un widget… opens the gallery on the bar's screen before closing", async () => {
  await open(BERTH);
  invoke.mockClear();
  fireEvent.click(screen.getByRole("menuitem", { name: "Ajouter un widget…" }));
  await waitFor(() => expect(sent()).toHaveLength(2));
  expect(sent()).toEqual([
    ["open_widget_gallery", { at: { kind: "monitor", id: MONITOR } }],
    ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
  ]);
  expect(screen.queryByRole("menu")).toBeNull();
});

test("empty recycle bin disables « Vider la Corbeille… »; a full one can be emptied", async () => {
  fake.binEmpty = true;
  await open(BERTH);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("recycle_bin_is_empty"));
  const empty = screen.getByRole("menuitem", { name: "Vider la Corbeille…" });
  expect(empty.getAttribute("aria-disabled")).toBe("true");
  fireEvent.click(empty);
  expect(invoke).not.toHaveBeenCalledWith("session_action", { action: "emptyRecycleBin" });
  fake.binEmpty = false;
  await open(BERTH);
  const full = screen.getByRole("menuitem", { name: "Vider la Corbeille…" });
  await waitFor(() => expect(full.getAttribute("aria-disabled")).toBe("false"));
  fireEvent.click(full);
  expect(invoke).toHaveBeenCalledWith("session_action", { action: "emptyRecycleBin" });
});

test("app menu sends each action, which closes the panel in Rust before it runs", async () => {
  const cases: [string, string][] = [
    ["Réduire", "minimize"],
    ["Agrandir", "toggleMaximize"],
    ["Plein écran", "fullscreen"],
    ["Ancrer à gauche", "snapLeft"],
    ["Ancrer à droite", "snapRight"],
    ["Fermer la fenêtre", "close"],
    ["Quitter l'application", "quitApp"],
  ];
  for (const [label, action] of cases) {
    const menu = await open(APP);
    expect(menu.getAttribute("aria-label")).toBe("Bloc-notes");
    invoke.mockClear();
    fireEvent.click(screen.getByRole("menuitem", { name: label }));
    // A separate close raced the action: handled last, it restored a window « Réduire » had just minimized.
    expect(sent()).toEqual([["app_action", { action }]]);
    expect(screen.queryByRole("menu")).toBeNull();
  }
});

test("app menu snaps with Berth's Ctrl Alt arrows and offers « Restaurer » for a maximized window", async () => {
  fake.maximized = true;
  await open(APP);
  const left = screen.getByRole("menuitem", { name: "Ancrer à gauche" });
  expect(left.textContent).toBe("Ancrer à gaucheCtrl Alt ←");
  expect(left.getAttribute("aria-keyshortcuts")).toBe("Control+Alt+ArrowLeft");
  expect(screen.getByRole("menuitem", { name: "Ancrer à droite" }).getAttribute("aria-keyshortcuts")).toBe("Control+Alt+ArrowRight");
  fireEvent.click(await screen.findByRole("menuitem", { name: "Restaurer" }));
  expect(sent().at(-1)).toEqual(["app_action", { action: "toggleMaximize" }]);
});

test("help menu asks the app for its help", async () => {
  await open({ kind: "help" });
  fireEvent.click(screen.getByRole("menuitem", { name: "Aide de Bloc-notes" }));
  expect(sent()).toEqual([["app_action", { action: "help" }]]);
  expect(screen.queryByRole("menu")).toBeNull();
});

test("window menu lists windows and activates one; Rust closes the panel", async () => {
  fake.windows = [
    { id: 4, title: "notes.txt - Bloc-notes", current: true },
    { id: 5, title: "todo.txt - Bloc-notes", current: false },
  ];
  await open({ kind: "windowMenu" });
  const current = await screen.findByRole("menuitemradio", { name: "notes.txt - Bloc-notes" });
  expect(current.getAttribute("aria-checked")).toBe("true");
  fireEvent.click(screen.getByRole("menuitemradio", { name: "todo.txt - Bloc-notes" }));
  expect(sent().at(-1)).toEqual(["app_activate", { id: 5 }]);
  expect(sent()).not.toContainEqual(["close_panel", expect.anything()]);
  expect(screen.queryByRole("menu")).toBeNull();
});

test("window menu says when the app has no window", async () => {
  await open({ kind: "windowMenu" });
  expect(await screen.findByText("Aucune fenêtre")).toBeTruthy();
});
