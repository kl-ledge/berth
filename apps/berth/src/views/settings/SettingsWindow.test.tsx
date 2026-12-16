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

/** The latest value of the window's `useTargetHighlight`, as the hook returned it. */
const lastHighlight: { current?: { lit: boolean; key: number } } = {};
vi.mock("./jump", async (importOriginal) => {
  const original = await importOriginal<typeof import("./jump")>();
  return {
    ...original,
    useTargetHighlight: (initial: boolean) => {
      const result = original.useTargetHighlight(initial);
      lastHighlight.current = result;
      return result;
    },
  };
});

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
  expect(labels).toEqual(["Apparence", "Barre du haut", "Dock", "Widgets", "Configuration", "Fenêtres", "Général", "À propos"]);
});

const disclosure = () => screen.getByRole("button", { name: "Configuration des widgets" });
const subLabels = () =>
  within(screen.getByRole("navigation", { name: "Pages des réglages" }))
    .queryAllByRole("button")
    .map((b) => b.textContent)
    .filter((t) => ["Météo", "Avions", "League of Legends"].includes(t ?? ""));

test("the widget configuration list is folded by default", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  expect(disclosure().getAttribute("aria-expanded")).toBe("false");
  const controls = disclosure().getAttribute("aria-controls");
  expect(controls).toBeTruthy();
  expect(document.getElementById(controls as string)).not.toBeNull();
  expect(subLabels()).toEqual([]);
});

test("the disclosure is a native button (Enter and Space toggle it), opens and closes, keeping page ids", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(heading()).toBe("Apparence"));
  // jsdom does not turn Enter/Space into a click; a native button does it in the browser.
  expect(disclosure().tagName).toBe("BUTTON");
  expect(disclosure().getAttribute("type")).toBe("button");
  fireEvent.click(disclosure());
  expect(disclosure().getAttribute("aria-expanded")).toBe("true");
  expect(subLabels()).toEqual(["Météo", "Avions", "League of Legends"]);
  fireEvent.click(disclosure());
  expect(disclosure().getAttribute("aria-expanded")).toBe("false");
  expect(subLabels()).toEqual([]);
  fireEvent.click(disclosure());
  fireEvent.click(screen.getByRole("button", { name: "Avions" }));
  expect(heading()).toBe("Avions");
  expect(current()).toEqual(["Avions"]);
});

test.each([
  ["weather", "Météo"],
  ["aircraft", "Avions"],
  ["lol", "League of Legends"],
] as const)("the disclosure is open when the window starts on %s", async (page, label) => {
  render(<SettingsWindow page={page} />);
  await waitFor(() => expect(heading()).toBe(label));
  expect(disclosure().getAttribute("aria-expanded")).toBe("true");
  expect(current()).toEqual([label]);
});

test("it opens when Rust switches the window to a widget page", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "weather", highlight: false } }));
  await waitFor(() => expect(heading()).toBe("Météo"));
  expect(disclosure().getAttribute("aria-expanded")).toBe("true");
});

test("starts on the page of its URL", async () => {
  render(<SettingsWindow page="widgets" />);
  await waitFor(() => expect(heading()).toBe("Widgets"));
});

test("an open window switches to the page Rust sends, and ignores anything else", async () => {
  render(<SettingsWindow page="appearance" />);
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "widgets", highlight: false } }));
  await waitFor(() => expect(heading()).toBe("Widgets"));
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: "about" }));
  expect(heading()).toBe("Widgets");
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "nowhere", highlight: false } }));
  expect(heading()).toBe("Widgets");
});

test("a window opened lit starts lit, a lit jump relights it and a plain re-open clears it", async () => {
  render(<SettingsWindow page="weather" highlight />);
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  expect(lastHighlight.current?.lit).toBe(true);
  const key = lastHighlight.current?.key ?? 0;
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "aircraft", highlight: true } }));
  expect(lastHighlight.current?.lit).toBe(true);
  expect(lastHighlight.current?.key).toBe(key + 1);
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "dock", highlight: false } }));
  expect(lastHighlight.current?.lit).toBe(false);
  await waitFor(() => expect(heading()).toBe("Dock"));
});

test("opening About again folds the credits", async () => {
  const { container } = render(<SettingsWindow page="about" />);
  const credits = () => container.querySelector("details");
  await waitFor(() => expect(credits()).toBeTruthy());
  await waitFor(() => expect(handlers.has(SETTINGS_PAGE_EVENT)).toBe(true));
  credits()?.setAttribute("open", "");
  expect(credits()?.open).toBe(true);
  act(() => handlers.get(SETTINGS_PAGE_EVENT)?.({ payload: { page: "about", highlight: false } }));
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
