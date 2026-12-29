// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { PanelTarget } from "../../lib/snapshot";
import { PANEL_WIDTH } from "./control/ControlCenter";
import { CLOCK_PANEL_WIDTH } from "./clock/ClockPanel";
import { fake, ICON, MONITOR, panelCalls, renderBar, resetFake, snapshotOf, START_MENU, withPanel } from "./testing";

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

beforeEach(() => resetFake(invoke));
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

/** Rust publishes the bar with `target`'s panel open on this bar, or none. */
const pressPanel = (target: PanelTarget | null) => act(() => pushSnapshot?.({ payload: snapshotOf(withPanel(target)) }));

/** Places `button`'s box `left` CSS px from the window's left edge, as the browser measures it. */
function placeAt(button: HTMLElement, left: number) {
  vi.spyOn(button, "getBoundingClientRect").mockReturnValue({
    x: left,
    y: 4,
    left,
    top: 4,
    right: left + 60,
    bottom: 28,
    width: 60,
    height: 24,
    toJSON: () => ({}),
  });
}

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

test("names the Start menu, with nothing to open and no application menus", async () => {
  fake.bar = { ...fake.bar, app: START_MENU };
  const { container } = await renderBar();
  expect(screen.getByText("Démarrer")).toBeTruthy();
  for (const name of ["Démarrer", "Fenêtre", "Aide"]) expect(screen.queryByRole("button", { name })).toBeNull();
  expect(container.querySelector(".berth-bar-app svg")).not.toBeNull();
  expect(invoke).not.toHaveBeenCalledWith("app_icon", expect.anything());
});

test("a menu button opens its panel under itself, the Berth menu 8 px from the bar's edge", async () => {
  await renderBar();
  placeAt(screen.getByRole("button", { name: "Bloc-notes" }), 41);
  fireEvent.click(screen.getByRole("button", { name: "Menu Berth" }), { detail: 1 });
  fireEvent.click(screen.getByRole("button", { name: "Bloc-notes" }), { detail: 1 });
  expect(panelCalls(invoke)).toEqual([
    ["open_panel", { monitor: MONITOR, target: { kind: "berthMenu" }, anchorX: 8, focusFirst: false }],
    ["open_panel", { monitor: MONITOR, target: { kind: "appMenu", index: 0 }, anchorX: 41, focusFirst: false }],
  ]);
  // The bar window is the strip alone: nothing grows under it, no backdrop.
  expect(screen.queryByRole("button", { name: "Fermer le panneau" })).toBeNull();
  expect(screen.queryByRole("menu")).toBeNull();
});

test("at a bar scale of 125 %, a panel hangs at the button's left edge as measured on screen", async () => {
  fake.pct = 125;
  await renderBar();
  await waitFor(() => expect(document.querySelector<HTMLElement>(".berth-bar")?.style.zoom).toBe("1.25"));
  // Measured through the strip's zoom: 41 px at 100 % is 51.25 px at 125 %, in the window's logical pixels.
  placeAt(screen.getByRole("button", { name: "Fenêtre" }), 51.25);
  fireEvent.click(screen.getByRole("button", { name: "Fenêtre" }), { detail: 1 });
  fireEvent.click(screen.getByRole("button", { name: "Menu Berth" }), { detail: 1 });
  expect(panelCalls(invoke)).toEqual([
    ["open_panel", { monitor: MONITOR, target: { kind: "windowMenu" }, anchorX: 51.25, focusFirst: false }],
    ["open_panel", { monitor: MONITOR, target: { kind: "berthMenu" }, anchorX: 8, focusFirst: false }],
  ]);
});

test("the control center and the clock panel open 8 px from the bar's right edge", async () => {
  await renderBar();
  fireEvent.click(screen.getByRole("button", { name: /^Centre de contrôle/ }), { detail: 1 });
  fireEvent.click(screen.getByRole("button", { name: /\d\d:\d\d/ }), { detail: 1 });
  expect(panelCalls(invoke)).toEqual([
    ["open_panel", { monitor: MONITOR, target: { kind: "control" }, anchorX: window.innerWidth - 8 - PANEL_WIDTH, focusFirst: false }],
    ["open_panel", { monitor: MONITOR, target: { kind: "clock" }, anchorX: window.innerWidth - 8 - CLOCK_PANEL_WIDTH, focusFirst: false }],
  ]);
});

test("the open panel presses its button; a click on it closes the panel", async () => {
  await renderBar();
  const app = screen.getByRole("button", { name: "Bloc-notes" });
  expect(app.getAttribute("aria-expanded")).toBe("false");
  pressPanel({ kind: "appMenu", index: 0 });
  expect(app.getAttribute("aria-expanded")).toBe("true");
  expect(screen.getByRole("button", { name: "Menu Berth" }).getAttribute("aria-expanded")).toBe("false");
  fireEvent.click(app, { detail: 1 });
  expect(panelCalls(invoke)).toEqual([["close_panel", { choice: "dismiss" }]]);
  pressPanel(null);
  expect(app.getAttribute("aria-expanded")).toBe("false");
});

test("a panel open on another monitor's bar presses nothing here", async () => {
  await renderBar();
  act(() => pushSnapshot?.({ payload: snapshotOf({ ...fake.bar, panel: { monitor: "other", target: { kind: "berthMenu" } } }) }));
  expect(screen.getByRole("button", { name: "Menu Berth" }).getAttribute("aria-expanded")).toBe("false");
  fireEvent.pointerEnter(screen.getByRole("button", { name: "Aide" }));
  expect(panelCalls(invoke)).toEqual([]);
});

test("while a panel is open, hovering another menu button opens its menu instead", async () => {
  await renderBar();
  fireEvent.pointerEnter(screen.getByRole("button", { name: "Aide" }));
  expect(panelCalls(invoke)).toEqual([]);
  pressPanel({ kind: "berthMenu" });
  placeAt(screen.getByRole("button", { name: "Aide" }), 160);
  fireEvent.pointerEnter(screen.getByRole("button", { name: "Menu Berth" }));
  fireEvent.pointerEnter(screen.getByRole("button", { name: "Aide" }));
  expect(panelCalls(invoke)).toEqual([["open_panel", { monitor: MONITOR, target: { kind: "help" }, anchorX: 160, focusFirst: false }]]);
});

test("while a panel is open, a press elsewhere on the bar closes it; a press on a panel button does not", async () => {
  const { container } = await renderBar();
  const strip = container.querySelector(".berth-bar") as HTMLElement;
  fireEvent.pointerDown(strip);
  expect(panelCalls(invoke)).toEqual([]);
  pressPanel({ kind: "control" });
  fireEvent.pointerDown(screen.getByRole("button", { name: "Menu Berth" }));
  expect(panelCalls(invoke)).toEqual([]);
  fireEvent.pointerDown(strip);
  expect(panelCalls(invoke)).toEqual([["close_panel", { choice: "dismiss" }]]);
});

test("bar root zoom follows barPct", async () => {
  fake.pct = 125;
  const { container } = await renderBar();
  await waitFor(() => expect(container.querySelector<HTMLElement>(".berth-bar")?.style.zoom).toBe("1.25"));
});

test("the tray sits between the menus and the status group", async () => {
  await renderBar();
  const chevron = screen.getByRole("button", { name: /^Icônes masquées/ });
  const status = screen.getByRole("group", { name: "État du système" });
  const help = screen.getByRole("button", { name: "Aide" });
  expect(help.compareDocumentPosition(chevron) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(chevron.compareDocumentPosition(status) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});
