// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { PanelTarget } from "../../lib/snapshot";
import { fake, MONITOR, resetFake, sentBy } from "../bar/testing";
import { PanelWindow } from "./PanelWindow";
import { listeners, openingOf, renderPanel, type Handler } from "./testing";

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
  fake.barWidgets = ["music", "aircraft"];
});
afterEach(cleanup);

/** What the menu sent, without the panel's `show_panel` answers. */
const sent = () => sentBy(invoke).filter((call) => call[0] !== "show_panel");

/** The texts of the menu's items, in order. */
const items = (menu: HTMLElement) => Array.from(menu.querySelectorAll('[role^="menuitem"]')).map((item) => item.textContent);

const AIRCRAFT: PanelTarget = { kind: "barWidget", widget: "aircraft" };
const MUSIC: PanelTarget = { kind: "barWidget", widget: "music" };

test("the aircraft menu shows its header, its settings, Modifier la barre and Retirer, and no left or right", async () => {
  await renderPanel(AIRCRAFT);
  const menu = screen.getByRole("menu", { name: "Avions" });
  expect(items(menu)).toEqual(["Réglages du widget…", "Modifier la barre…", "Retirer de la barre"]);
  expect(menu.textContent).toContain("Avions");
  expect(menu.textContent).toContain("Les avions qui passent au-dessus");
  expect(items(menu).some((label) => /gauche|droite/i.test(label ?? ""))).toBe(false);
  expect(menu.querySelectorAll('[role="separator"]')).toHaveLength(2);
});

test("a widget without a settings page has no Réglages du widget", async () => {
  await renderPanel(MUSIC);
  expect(items(screen.getByRole("menu", { name: "Musique" }))).toEqual(["Modifier la barre…", "Retirer de la barre"]);
});

test("Retirer de la barre is the danger row and removes the widget", async () => {
  await renderPanel(AIRCRAFT);
  const remove = screen.getByRole("menuitem", { name: "Retirer de la barre" });
  expect(remove.getAttribute("data-tone")).toBe("danger");
  invoke.mockClear();
  fireEvent.click(remove);
  expect(sent()).toEqual([
    ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
    ["set_bar_widgets", { kinds: ["music"] }],
  ]);
});

test("Modifier la barre opens the bar editor on the same bar", async () => {
  await renderPanel(AIRCRAFT);
  invoke.mockClear();
  fireEvent.click(screen.getByRole("menuitem", { name: "Modifier la barre…" }));
  expect(sent()).toEqual([["open_panel", { monitor: MONITOR, target: { kind: "barEdit" }, anchorX: 0, focusFirst: false }]]);
  expect(sent().some((call) => call[0] === "close_panel")).toBe(false);
});

test("Réglages du widget opens its page, then closes", async () => {
  await renderPanel(AIRCRAFT);
  invoke.mockClear();
  fireEvent.click(screen.getByRole("menuitem", { name: "Réglages du widget…" }));
  await waitFor(() => expect(sent()).toHaveLength(2));
  expect(sent()).toEqual([
    ["open_settings", { page: "aircraft" }],
    ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
  ]);
});

test("a widget no longer in the bar closes its menu", async () => {
  fake.barWidgets = ["music"];
  const opening = openingOf(AIRCRAFT);
  render(<PanelWindow opening={opening} />);
  await waitFor(() => expect(sent()).toContainEqual(["close_panel", { choice: "dismiss", count: opening.count }]));
  expect(screen.queryByRole("menu")).toBeNull();
});
