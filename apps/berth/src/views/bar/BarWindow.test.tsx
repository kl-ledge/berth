// @vitest-environment jsdom
import { cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fake, ICON, openMenu, renderBar, resetFake, sentBy } from "./testing";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

beforeEach(() => resetFake(invoke));
afterEach(cleanup);

const sent = () => sentBy(invoke);

/** The accessible names of the menu's items, in order. */
const items = (menu: HTMLElement) =>
  Array.from(menu.querySelectorAll('[role^="menuitem"]')).map((item) => item.textContent);

test("shows the active app name and icon, « Bureau » without app", async () => {
  const { container, unmount } = await renderBar();
  const app = screen.getByRole("button", { name: "Bloc-notes" });
  expect(app.getAttribute("aria-haspopup")).toBe("menu");
  await waitFor(() => expect(container.querySelector(`img[src="${ICON}"]`)).not.toBeNull());
  expect(invoke).toHaveBeenCalledWith("app_icon", { id: "icon-1" });
  unmount();

  fake.bar = { ...fake.bar, app: null };
  const desktop = await renderBar();
  expect(screen.getByText("Bureau")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Bureau" })).toBeNull();
  expect(desktop.container.querySelector(".berth-bar img")).toBeNull();
});

test("Berth menu lists Rechercher with Alt Espace, and no window switcher", async () => {
  await renderBar();
  const menu = await openMenu("Menu Berth");
  expect(items(menu)).toEqual([
    "À propos de Berth",
    "Réglages de Berth…",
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
  for (const state of ["idle", "checking", "failed"] as const) {
    fake.update = { state };
    await renderBar();
    await openMenu("Menu Berth");
    expect(screen.queryByRole("menuitem", { name: /Mise à jour/ })).toBeNull();
    cleanup();
  }
  fake.update = { state: "downloading", version: "0.3.0" };
  await renderBar();
  await openMenu("Menu Berth");
  expect(screen.queryByRole("menuitem", { name: /Mise à jour/ })).toBeNull();
  cleanup();

  fake.update = { state: "ready", version: "0.3.0" };
  await renderBar();
  const menu = await openMenu("Menu Berth");
  expect(items(menu).slice(0, 4)).toEqual([
    "À propos de Berth",
    "Réglages de Berth…",
    "Mise à jour prête0.3.0",
    "RechercherAlt Espace",
  ]);
  fireEvent.click(screen.getByRole("menuitem", { name: /Mise à jour prête/ }));
  expect(sent().at(-1)).toEqual(["install_update"]);
  expect(screen.queryByRole("menu")).toBeNull();
});

test("each Berth menu entry sends its intent", async () => {
  await renderBar();
  const cases: [string, string, unknown][] = [
    ["Ouvrir la Corbeille", "session_action", { action: "openRecycleBin" }],
    ["Verrouiller", "session_action", { action: "lock" }],
    ["Mettre en veille", "session_action", { action: "sleep" }],
    ["Redémarrer…", "session_action", { action: "restart" }],
    ["Éteindre…", "session_action", { action: "shutDown" }],
    ["Quitter Berth", "quit", undefined],
  ];
  for (const [label, command, args] of cases) {
    await openMenu("Menu Berth");
    fireEvent.click(screen.getByRole("menuitem", { name: label }));
    expect(sent().at(-1)).toEqual(args === undefined ? [command] : [command, args]);
    expect(screen.queryByRole("menu")).toBeNull();
  }
});

test("Réglages opens before the menu gives the foreground back", async () => {
  await renderBar();
  for (const [label, page] of [
    ["Réglages de Berth…", undefined],
    ["À propos de Berth", "about"],
  ] as const) {
    await openMenu("Menu Berth");
    invoke.mockClear();
    fireEvent.click(screen.getByRole("menuitem", { name: label }));
    await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
    expect(sent()).toEqual([
      ["open_settings", { page }],
      ["bar_panel", { open: false }],
    ]);
  }
});

test("Rechercher opens the search panel before the menu gives the foreground back", async () => {
  await renderBar();
  await openMenu("Menu Berth");
  invoke.mockClear();
  fireEvent.click(screen.getByRole("menuitem", { name: /Rechercher/ }));
  await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
  expect(sent()).toEqual([["open_search"], ["bar_panel", { open: false }]]);
});

test("empty recycle bin disables « Vider la Corbeille… »", async () => {
  fake.binEmpty = true;
  await renderBar();
  await openMenu("Menu Berth");
  const empty = screen.getByRole("menuitem", { name: "Vider la Corbeille…" });
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("recycle_bin_is_empty"));
  expect(empty.getAttribute("aria-disabled")).toBe("true");
  fireEvent.click(empty);
  expect(invoke).not.toHaveBeenCalledWith("session_action", { action: "emptyRecycleBin" });
});

test("a full recycle bin can be emptied", async () => {
  await renderBar();
  await openMenu("Menu Berth");
  const empty = screen.getByRole("menuitem", { name: "Vider la Corbeille…" });
  await waitFor(() => expect(empty.getAttribute("aria-disabled")).toBe("false"));
  fireEvent.click(empty);
  expect(invoke).toHaveBeenCalledWith("session_action", { action: "emptyRecycleBin" });
});

test("app menu sends each action, which closes the panel in Rust before it runs", async () => {
  await renderBar();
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
    await openMenu("Bloc-notes");
    fireEvent.click(screen.getByRole("menuitem", { name: label }));
    // A separate `bar_panel` close raced the action: handled last, it restored a window
    // « Réduire » had just minimized.
    expect(sent().slice(-2)).toEqual([
      ["bar_panel", { open: true }],
      ["app_action", { action }],
    ]);
    expect(screen.queryByRole("menu")).toBeNull();
  }
});

test("app menu snaps with Berth's Ctrl Alt arrows, not Win arrows", async () => {
  await renderBar();
  await openMenu("Bloc-notes");
  const left = screen.getByRole("menuitem", { name: "Ancrer à gauche" });
  const right = screen.getByRole("menuitem", { name: "Ancrer à droite" });
  expect(left.textContent).toBe("Ancrer à gaucheCtrl Alt ←");
  expect(right.textContent).toBe("Ancrer à droiteCtrl Alt →");
  expect(left.getAttribute("aria-keyshortcuts")).toBe("Control+Alt+ArrowLeft");
  expect(right.getAttribute("aria-keyshortcuts")).toBe("Control+Alt+ArrowRight");
});

test("app menu offers « Restaurer » for a maximized window", async () => {
  fake.maximized = true;
  await renderBar();
  await openMenu("Bloc-notes");
  fireEvent.click(await screen.findByRole("menuitem", { name: "Restaurer" }));
  expect(sent().at(-1)).toEqual(["app_action", { action: "toggleMaximize" }]);
});

test("app menu offers « Agrandir » for a window that is not maximized", async () => {
  await renderBar();
  await openMenu("Bloc-notes");
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("app_maximized"));
  expect(screen.getByRole("menuitem", { name: "Agrandir" })).toBeTruthy();
  expect(screen.queryByRole("menuitem", { name: "Restaurer" })).toBeNull();
});

test("help menu asks the app for its help", async () => {
  await renderBar();
  await openMenu("Aide");
  fireEvent.click(screen.getByRole("menuitem", { name: "Aide de Bloc-notes" }));
  expect(sent().at(-1)).toEqual(["app_action", { action: "help" }]);
  expect(sent()).not.toContainEqual(["bar_panel", { open: false }]);
  expect(screen.queryByRole("menu")).toBeNull();
});

test("window menu lists windows and activates one", async () => {
  fake.windows = [
    { id: 4, title: "notes.txt - Bloc-notes", current: true },
    { id: 5, title: "todo.txt - Bloc-notes", current: false },
  ];
  await renderBar();
  await openMenu("Fenêtre");
  const current = await screen.findByRole("menuitemradio", { name: "notes.txt - Bloc-notes" });
  expect(current.getAttribute("aria-checked")).toBe("true");
  const other = screen.getByRole("menuitemradio", { name: "todo.txt - Bloc-notes" });
  expect(other.getAttribute("aria-checked")).toBe("false");
  fireEvent.click(other);
  // Rust closes the panel and gives the chosen window the foreground; a close sent apart
  // could give it back to the window in front at the opening afterwards.
  expect(sent().at(-1)).toEqual(["app_activate", { id: 5 }]);
  expect(sent()).not.toContainEqual(["bar_panel", { open: false }]);
  expect(screen.queryByRole("menu")).toBeNull();
});

test("window menu says when the app has no window", async () => {
  await renderBar();
  await openMenu("Fenêtre");
  expect(await screen.findByText("Aucune fenêtre")).toBeTruthy();
});

test("opening a menu asks for the panel, closing gives it back", async () => {
  await renderBar();
  expect(screen.queryByRole("button", { name: "Fermer le panneau" })).toBeNull();
  await openMenu("Menu Berth");
  expect(sent()).toContainEqual(["bar_panel", { open: true }]);

  // Hovering another menu button switches menus without giving the panel back.
  invoke.mockClear();
  fireEvent.pointerEnter(screen.getByRole("button", { name: "Bloc-notes" }));
  expect(screen.getByRole("menuitem", { name: "Réduire" })).toBeTruthy();
  expect(sent().filter((call) => call[0] === "bar_panel")).toEqual([]);

  fireEvent.click(screen.getByRole("button", { name: "Fermer le panneau" }));
  expect(sent()).toEqual([["bar_panel", { open: false }]]);
  expect(screen.queryByRole("menu")).toBeNull();
  expect(screen.queryByRole("button", { name: "Fermer le panneau" })).toBeNull();
});

test("the Berth menu sits under the bar, whatever its scale", async () => {
  fake.pct = 150;
  await renderBar();
  await waitFor(() => expect(document.querySelector<HTMLElement>(".berth-bar")?.style.zoom).toBe("1.5"));
  const menu = await openMenu("Menu Berth");
  expect(menu.style.top).toBe("54px");
  expect(menu.style.left).toBe("8px");
  expect(menu.style.width).toBe("250px");
});

test("bar root zoom follows barPct", async () => {
  fake.pct = 125;
  const { container } = await renderBar();
  await waitFor(() => expect(container.querySelector<HTMLElement>(".berth-bar")?.style.zoom).toBe("1.25"));
});

test("the status button opens the control center; a menu button switches to its menu", async () => {
  fake.bar = { ...fake.bar, status: { ...fake.bar.status, volume: { percent: 65, muted: false }, network: { kind: "wired" } } };
  await renderBar();
  fireEvent.click(screen.getByRole("button", { name: /^Centre de contrôle :/ }));
  expect(screen.getByRole("dialog", { name: "Centre de contrôle" })).toBeTruthy();
  fireEvent.pointerDown(screen.getByRole("button", { name: "Menu Berth" }));
  expect(screen.getByRole("dialog", { name: "Centre de contrôle" })).toBeTruthy();
  await openMenu("Menu Berth");
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(sent().filter(([name]) => name === "bar_panel")).toEqual([["bar_panel", { open: true }]]);
});

test("the tray sits between the menus and the status group", async () => {
  await renderBar();
  const chevron = screen.getByRole("button", { name: /^Icônes masquées/ });
  const status = screen.getByRole("group", { name: "État du système" });
  const help = screen.getByRole("button", { name: "Aide" });
  expect(help.compareDocumentPosition(chevron) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(chevron.compareDocumentPosition(status) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

