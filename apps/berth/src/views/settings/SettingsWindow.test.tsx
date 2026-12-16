// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, snapshot } from "./testing";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("./testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    return Promise.resolve(() => undefined);
  },
}));

/** The settings window's own event listeners (its glass report), by event name. */
const windowEvents = new Map<string, Handler>();
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({
    listen: (name: string, h: Handler) => {
      windowEvents.set(name, h);
      return Promise.resolve(() => undefined);
    },
  }),
}));

import { SETTINGS_PAGE_EVENT, SettingsWindow } from "./SettingsWindow";

beforeEach(() => {
  handlers.clear();
  windowEvents.clear();
  delete document.documentElement.dataset.surface;
  invoke.mockReset();
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : undefined));
});

afterEach(cleanup);

const heading = () => screen.getByRole("heading", { level: 1 }).textContent;
const current = () =>
  screen
    .getAllByRole("button")
    .filter((b) => b.getAttribute("aria-current") === "page")
    .map((b) => b.textContent);

test("sidebar switches pages and marks the current one", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  expect(current()).toEqual(["Apparence"]);
  for (const [label, title] of [
    ["Barre du haut", "Barre du haut"],
    ["Dock", "Dock"],
    ["Widgets", "Widgets"],
    ["Fenêtres", "Fenêtres"],
    ["Général", "Général"],
    ["À propos", "À propos"],
    ["Apparence", "Apparence"],
  ] as const) {
    fireEvent.click(screen.getByRole("button", { name: label }));
    expect(heading()).toBe(title);
    expect(current()).toEqual([label]);
  }
});

test("sidebar lists pages in the mockup order, Dock after Barre du haut", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  const labels = within(screen.getByRole("navigation", { name: "Pages des réglages" }))
    .getAllByRole("button")
    .map((b) => b.textContent);
  expect(labels).toEqual([
    "Apparence",
    "Barre du haut",
    "Dock",
    "Widgets",
    "Météo",
    "Avions",
    "League of Legends",
    "Fenêtres",
    "Général",
    "À propos",
  ]);
});

test("starts on the page of its URL", async () => {
  render(<SettingsWindow page="widgets" />);
  await waitFor(() => expect(heading()).toBe("Widgets"));
});

test("an open window switches to the page Rust sends, and ignores anything else", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: "widgets" }));
  await waitFor(() => expect(heading()).toBe("Widgets"));
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: "nowhere" }));
  expect(heading()).toBe("Widgets");
});

test("opening About again folds the credits", async () => {
  const { container } = render(<SettingsWindow page="about" />);
  const credits = () => container.querySelector("details");
  await waitFor(() => expect(credits()).toBeTruthy());
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  credits()?.setAttribute("open", "");
  expect(credits()?.open).toBe(true);
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: "about" }));
  expect(credits()?.open).toBe(false);
});

test("the cross hides the window", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  fireEvent.click(screen.getByRole("button", { name: "Fermer les réglages" }));
  expect(callsTo("close_settings")).toHaveLength(1);
});

test("the header drags the window", async () => {
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  expect(container.querySelectorAll("[data-tauri-drag-region]").length).toBeGreaterThan(0);
});

test("every control is reachable by keyboard and labelled", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  for (const label of ["Apparence", "Widgets", "Général", "À propos"]) {
    fireEvent.click(screen.getByRole("button", { name: label }));
    for (const role of ["button", "switch", "slider", "textbox"] as const) {
      const all = screen.queryAllByRole(role);
      // Testing Library only matches an element by name when it has an accessible name.
      expect(screen.queryAllByRole(role, { name: /\S/ }), `${label} ${role}`).toEqual(all);
      for (const control of all) {
        if ((control as HTMLButtonElement).disabled) continue;
        expect(control.tabIndex, `${label}: ${control.outerHTML.slice(0, 80)}`).toBeGreaterThanOrEqual(0);
      }
    }
  }
});

test("the window wears the snapshot's surface on its root, like the other windows", async () => {
  invoke.mockImplementation((name: string) =>
    Promise.resolve(name === "get_snapshot" ? { ...snapshot, settings: { ...snapshot.settings, surface: "translucent", glassPct: 60 } } : undefined),
  );
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(document.documentElement.dataset.surface).toBe("translucent"));
  expect(document.documentElement.style.getPropertyValue("--glass-k")).toBe("0.4");
});

test("the card is see-through only once Rust says the window's glass is on", async () => {
  invoke.mockImplementation((name: string) => Promise.resolve(name === "get_snapshot" ? snapshot : name === "popup_glass" ? false : undefined));
  const { container } = render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("popup_glass"));
  const card = () => container.querySelector(".berth-settings");
  expect(card()?.getAttribute("data-glass")).toBeNull();
  act(() => windowEvents.get("popup-glass")?.({ payload: true }));
  expect(card()?.getAttribute("data-glass")).toBe("on");
  act(() => windowEvents.get("popup-glass")?.({ payload: false }));
  expect(card()?.getAttribute("data-glass")).toBeNull();
});
