// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalBarEntry, ExternalWidget, PanelTarget } from "../../lib/snapshot";
import { line, text, withBar } from "../bar/testingLine";
import { fake, MONITOR, resetFake, sentBy, snapshotOf } from "../bar/testing";
import { PanelWindow } from "./PanelWindow";
import { listeners, openingOf, renderPanel, type Handler } from "./testing";

const invoke = vi.fn();

/** What the fake widget's `barMenu` answers; a test sets it, or makes it throw. */
const barMenu = vi.fn<(data: unknown) => unknown[]>();
vi.mock("@berth/widgets", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@berth/widgets")>();
  const fakeManifest = {
    ...actual.manifestFor("aircraft"),
    kind: "fake",
    name: "Faux",
    settingsPage: "aircraft",
    select: () => ({ seen: true }),
    barMenu: (data: unknown) => barMenu(data),
  };
  return { ...actual, manifestFor: (kind: string) => (kind === "fake" ? fakeManifest : actual.manifestFor(kind)) };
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
  barMenu.mockReset();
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
  expect(items(menu)).toEqual(["Réglages de Avions…", "Modifier la barre…", "Retirer de la barre"]);
  expect(menu.textContent).toContain("Avions");
  expect(menu.textContent).toContain("Les avions qui passent au-dessus");
  expect(items(menu).some((label) => /gauche|droite/i.test(label ?? ""))).toBe(false);
  expect(menu.querySelectorAll('[role="separator"]')).toHaveLength(2);
});

/** A session the music widget shows in the bar. */
const PLAYING = { title: "Titre", artist: "Artiste", playing: true, positionMs: 0, durationMs: 1, artId: null };

test("a widget without a settings page has no Réglages du widget", async () => {
  fake.media = PLAYING;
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
  fireEvent.click(screen.getByRole("menuitem", { name: "Réglages de Avions…" }));
  await waitFor(() => expect(sent()).toHaveLength(2));
  expect(sent()).toEqual([
    ["open_settings", { page: "aircraft", highlight: true }],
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

test("the music menu closes when playback stops and its bar view hides", async () => {
  fake.media = PLAYING;
  const opening = openingOf(MUSIC);
  render(<PanelWindow opening={opening} />);
  await waitFor(() => expect(screen.getByRole("menu", { name: "Musique" })).toBeTruthy());
  invoke.mockClear();
  act(() => {
    fake.media = null;
    listeners.get("berth://snapshot")?.({ payload: snapshotOf(fake.bar) });
  });
  await waitFor(() => expect(sent()).toContainEqual(["close_panel", { choice: "dismiss", count: opening.count }]));
  expect(screen.queryByRole("menu")).toBeNull();
});

const FAKE: PanelTarget = { kind: "barWidget", widget: "fake" as never };

test("a widget's own entries come first, then a rule, then the usual entries", async () => {
  fake.barWidgets = ["fake" as never];
  barMenu.mockReturnValue([{ label: "Préchauffer", action: "preheat", payload: { on: true } }]);
  await renderPanel(FAKE);
  const menu = screen.getByRole("menu", { name: "Faux" });
  expect(items(menu)).toEqual(["Préchauffer", "Réglages de Faux…", "Modifier la barre…", "Retirer de la barre"]);
  expect(menu.querySelectorAll('[role="separator"]')).toHaveLength(3);
  expect(barMenu).toHaveBeenCalledWith({ seen: true });
});

test("choosing a widget entry closes the menu and sends its action", async () => {
  fake.barWidgets = ["fake" as never];
  barMenu.mockReturnValue([{ label: "Préchauffer", action: "preheat", payload: { on: true } }]);
  await renderPanel(FAKE);
  invoke.mockClear();
  fireEvent.click(screen.getByRole("menuitem", { name: "Préchauffer" }));
  expect(sent()).toEqual([
    ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
    ["bar_widget_action", { kind: "fake", name: "preheat", payload: { on: true } }],
  ]);
});

test("an entry without a payload sends null, which the Rust side can read", async () => {
  fake.barWidgets = ["fake" as never];
  barMenu.mockReturnValue([{ label: "Préchauffer", action: "preheat" }]);
  await renderPanel(FAKE);
  invoke.mockClear();
  fireEvent.click(screen.getByRole("menuitem", { name: "Préchauffer" }));
  expect(sent()).toContainEqual(["bar_widget_action", { kind: "fake", name: "preheat", payload: null }]);
});

test("a widget entry's glyph is drawn at the row's end, hidden from assistive technology", async () => {
  fake.barWidgets = ["fake" as never];
  barMenu.mockReturnValue([{ label: "Préchauffer", action: "preheat", glyph: "M8 3v18" }]);
  await renderPanel(FAKE);
  const entry = screen.getByRole("menuitem", { name: "Préchauffer" });
  const icon = entry.querySelector(".berth-mi-icon");
  expect(icon?.getAttribute("aria-hidden")).toBe("true");
  expect(icon?.querySelector("path")?.getAttribute("d")).toBe("M8 3v18");
});

test("a disabled widget entry is aria-disabled and sends nothing", async () => {
  fake.barWidgets = ["fake" as never];
  barMenu.mockReturnValue([{ label: "Préchauffer", action: "preheat", disabled: true }]);
  await renderPanel(FAKE);
  invoke.mockClear();
  const entry = screen.getByRole("menuitem", { name: "Préchauffer" });
  expect(entry.getAttribute("aria-disabled")).toBe("true");
  fireEvent.click(entry);
  expect(sent()).toEqual([]);
});

test("a rejected widget action is not an unhandled rejection", async () => {
  fake.barWidgets = ["fake" as never];
  barMenu.mockReturnValue([{ label: "Préchauffer", action: "preheat" }]);
  await renderPanel(FAKE);
  const base = invoke.getMockImplementation();
  invoke.mockImplementation((name: string, ...rest: unknown[]) =>
    name === "bar_widget_action" ? Promise.reject(new Error("refused")) : base?.(name, ...rest),
  );
  const errors = vi.spyOn(console, "error").mockImplementation(() => undefined);
  fireEvent.click(screen.getByRole("menuitem", { name: "Préchauffer" }));
  await waitFor(() => expect(errors).toHaveBeenCalled());
  errors.mockRestore();
});

test("a barMenu that throws shows only the usual entries", async () => {
  fake.barWidgets = ["fake" as never];
  barMenu.mockImplementation(() => {
    throw new Error("boom");
  });
  const errors = vi.spyOn(console, "error").mockImplementation(() => undefined);
  await renderPanel(FAKE);
  expect(items(screen.getByRole("menu", { name: "Faux" }))).toEqual(["Réglages de Faux…", "Modifier la barre…", "Retirer de la barre"]);
  errors.mockRestore();
});

const COUNTDOWN: PanelTarget = { kind: "barWidget", widget: "countdown" };

test("the menu of an installed widget: its hint, its page with its settings lit, and the bar", async () => {
  fake.external = [withBar()];
  fake.barWidgets = ["countdown", "music"];
  await renderPanel(COUNTDOWN);
  const menu = screen.getByRole("menu", { name: "Compte à rebours" });
  expect(menu.textContent).toContain("Les jours qui restent");
  expect(items(menu)).toEqual(["Réglages de Compte à rebours…", "Modifier la barre…", "Retirer de la barre"]);
  fireEvent.click(screen.getByRole("menuitem", { name: "Réglages de Compte à rebours…" }));
  expect(sent()[0]).toEqual(["open_settings", { page: "widgets", highlight: true, target: { external: "countdown" } }]);
  fireEvent.click(screen.getByRole("menuitem", { name: "Retirer de la barre" }));
  expect(sent()).toContainEqual(["set_bar_widgets", { kinds: ["music"] }]);
});

test("a widget whose view froze can be loaded again from its menu", async () => {
  fake.external = [withBar({ kind: "stopped" })];
  fake.barWidgets = ["countdown"];
  await renderPanel(COUNTDOWN);
  expect(items(screen.getByRole("menu", { name: "Compte à rebours" }))[0]).toBe("Recharger");
  fireEvent.click(screen.getByRole("menuitem", { name: "Recharger" }));
  expect(sent()).toContainEqual(["external_bar_reload", { widget: "countdown" }]);
  expect(sent().some(([name]) => name === "close_panel")).toBe(true);
});

test("the open menu of an installed widget closes when it has nothing to show, or goes in error", async () => {
  for (const next of [withBar({ kind: "hidden" }), withBar(undefined, {}, { error: "widget.json est absent.", bar: null })]) {
    fake.external = [withBar()];
    fake.barWidgets = ["countdown"];
    await renderPanel(COUNTDOWN);
    invoke.mockClear();
    fake.external = [next];
    await act(async () => listeners.get("berth://snapshot")?.({ payload: snapshotOf(fake.bar) }));
    await waitFor(() => expect(sent().some(([name]) => name === "close_panel")).toBe(true));
    cleanup();
  }
});

const MEASURE: ExternalBarEntry = { label: "Mesurer", action: "measure", payload: { disk: "C:" }, icon: "M4 12h16", disabled: false };
const OPEN: ExternalBarEntry = { label: "Ouvrir", action: "open", payload: null, icon: null, disabled: true };
const RUNS: ExternalWidget["program"] = { state: "running" };
const STOPPED: ExternalWidget["program"] = { state: "stopped", message: "Le programme s’est arrêté." };
const withMenu = (menu: ExternalBarEntry[], widget: Partial<ExternalWidget> = {}) =>
  withBar(line([text("120 Go")], { menu }), {}, { program: RUNS, ...widget });
/** Opens the countdown's menu while the widget is `widget`. */
async function openInstalled(widget: ExternalWidget) {
  fake.external = [widget];
  fake.barWidgets = ["countdown"];
  await renderPanel(COUNTDOWN);
  invoke.mockClear();
  return screen.getByRole("menu", { name: "Compte à rebours" });
}
const publish = (widget: ExternalWidget) =>
  act(() => {
    fake.external = [widget];
    listeners.get("berth://snapshot")?.({ payload: snapshotOf(fake.bar) });
  });
const USUAL = ["Réglages de Compte à rebours…", "Modifier la barre…", "Retirer de la barre"];

test("the entries of an installed widget's line come first; one closes the menu and asks its program", async () => {
  const menu = await openInstalled(withMenu([MEASURE, OPEN]));
  expect(items(menu)).toEqual(["Mesurer", "Ouvrir", ...USUAL]);
  const measure = screen.getByRole("menuitem", { name: "Mesurer" });
  expect(measure.lastElementChild?.querySelector("path")?.getAttribute("d")).toBe("M4 12h16");
  const greyed = screen.getByRole("menuitem", { name: "Ouvrir" });
  expect(greyed.getAttribute("aria-disabled")).toBe("true");
  fireEvent.click(greyed);
  expect(sent()).toEqual([]);
  fireEvent.click(measure);
  expect(sent()).toEqual([
    ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
    ["external_bar_action", { widget: "countdown", action: "measure", payload: { disk: "C:" } }],
  ]);
});

test("the menu follows a new line, and the focus stays on the entry of the same label and action", async () => {
  const menu = await openInstalled(withMenu([MEASURE, OPEN]));
  screen.getByRole("menuitem", { name: "Mesurer" }).focus();
  publish(withMenu([{ ...OPEN, label: "Nouveau" }, OPEN, { ...MEASURE, payload: { disk: "D:" } }]));
  expect(items(menu)).toEqual(["Nouveau", "Ouvrir", "Mesurer", ...USUAL]);
  expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "Mesurer" }));
  fireEvent.click(document.activeElement as Element);
  expect(sent()).toContainEqual(["external_bar_action", { widget: "countdown", action: "measure", payload: { disk: "D:" } }]);
  publish(withMenu([]));
  expect(items(menu)).toEqual(USUAL);
  expect(document.activeElement).toBe(menu);
});

test("of two entries alike, the focus never passes from the one that goes to the other", async () => {
  const other = { ...MEASURE, payload: { disk: "D:" } };
  const menu = await openInstalled(withMenu([MEASURE, other]));
  screen.getAllByRole("menuitem", { name: "Mesurer" })[0]?.focus();
  publish(withMenu([other]));
  expect(items(menu)).toEqual(["Mesurer", ...USUAL]);
  expect(document.activeElement).toBe(menu);
});

test("the focus stays on one of two entries alike when their order changes", async () => {
  const other = { ...MEASURE, payload: { disk: "D:" } };
  await openInstalled(withMenu([MEASURE, other]));
  screen.getAllByRole("menuitem", { name: "Mesurer" })[0]?.focus();
  publish(withMenu([other, MEASURE]));
  expect(document.activeElement).toBe(screen.getAllByRole("menuitem", { name: "Mesurer" })[1]);
});

test("a widget that waits for an agreement offers « Autoriser… », which opens the question on its page", async () => {
  const menu = await openInstalled(withMenu([MEASURE], { allowed: false }));
  expect(items(menu)).toEqual(["Autoriser…", ...USUAL]);
  fireEvent.click(screen.getByRole("menuitem", { name: "Autoriser…" }));
  await waitFor(() => expect(sent()).toHaveLength(2));
  expect(sent()).toEqual([
    ["open_settings", { page: "widgets", highlight: true, target: { allow: "countdown" } }],
    ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
  ]);
});

test("a program that gave up greys the entries, and « Relancer » starts it again", async () => {
  const menu = await openInstalled(withMenu([MEASURE], { program: STOPPED }));
  expect(items(menu)).toEqual(["Mesurer", "Relancer", ...USUAL]);
  fireEvent.click(screen.getByRole("menuitem", { name: "Mesurer" }));
  expect(sent()).toEqual([]);
  fireEvent.click(screen.getByRole("menuitem", { name: "Relancer" }));
  expect(sent()).toEqual([
    ["close_panel", { choice: "dismiss", count: expect.any(Number) }],
    ["external_restart", { widget: "countdown" }],
  ]);
});
