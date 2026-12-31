// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import type { ExternalWidget, SettingsView, Snapshot, TileView } from "../../../lib/snapshot";
import { callsTo, invoke, settingsWith, snapshot } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Widgets } from "./Widgets";

const onOpen = vi.fn();
const list = (settings: Partial<SettingsView> = {}, changes: Partial<Snapshot> = {}) => (
  <Widgets snapshot={{ ...snapshot, ...changes, settings: settingsWith(settings) }} onOpen={onOpen} />
);
/** The rows of the group under the heading `title`: the name and what is said of each. */
const rows = (title: string) =>
  [...screen.getByRole("region", { name: title }).querySelectorAll(".berth-lw")].map((row) => [
    row.querySelector(".berth-row-label")?.textContent,
    document.getElementById(row.getAttribute("aria-describedby") ?? "")?.textContent,
  ]);
const tile = (id: number, kind: string) => ({ ...snapshot.tiles[0], id, kind }) as TileView;

beforeEach(() => {
  onOpen.mockClear();
  vi.useFakeTimers();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const wait = (ms: number) => act(async () => void (await vi.advanceTimersByTimeAsync(ms)));
const slider = () => screen.getByRole("slider", { name: "Taille" });

test("widget scale sends set_widget_pct with the slider value", async () => {
  render(list());
  expect(slider().getAttribute("min")).toBe("75");
  expect(slider().getAttribute("max")).toBe("150");
  expect(slider().getAttribute("step")).toBe("5");
  // Keyboard steps: the value shows at once, one command 150 ms after the last step.
  fireEvent.change(slider(), { target: { value: "105" } });
  fireEvent.change(slider(), { target: { value: "110" } });
  expect(screen.getByText("110 %")).toBeTruthy();
  await wait(149);
  expect(callsTo("set_widget_pct")).toEqual([]);
  await wait(1);
  expect(callsTo("set_widget_pct")).toEqual([{ pct: 110 }]);
  // A drag: the value follows the pointer; one command when it is released.
  fireEvent.pointerDown(slider());
  for (const value of ["115", "120", "125"]) fireEvent.change(slider(), { target: { value } });
  expect(screen.getByText("125 %")).toBeTruthy();
  await wait(500);
  expect(callsTo("set_widget_pct")).toEqual([{ pct: 110 }]);
  fireEvent.pointerUp(window);
  expect(callsTo("set_widget_pct")).toEqual([{ pct: 110 }, { pct: 125 }]);
  await wait(500);
  expect(callsTo("set_widget_pct")).toHaveLength(2);
});

test("the scale follows a new snapshot", () => {
  const { rerender } = render(list({ widgetPct: 100 }));
  rerender(list({ widgetPct: 135 }));
  expect((slider() as HTMLInputElement).value).toBe("135");
  expect(screen.getByText("135 %")).toBeTruthy();
});

test("lock switch reflects the snapshot and sends set_locked", () => {
  const { rerender } = render(list({ locked: false }));
  const lock = screen.getByRole("switch", { name: "Verrouiller la disposition" });
  expect(lock.getAttribute("aria-checked")).toBe("false");
  expect(screen.getByText("Les widgets ne se déplacent plus à la souris.")).toBeTruthy();
  fireEvent.click(lock);
  expect(callsTo("set_locked")).toEqual([{ locked: true }]);
  rerender(list({ locked: true }));
  expect(screen.getByRole("switch", { name: "Verrouiller la disposition" }).getAttribute("aria-checked")).toBe("true");
});

test("the scale and the lock come first, then the installed widgets, then Berth's", () => {
  render(list());
  expect(screen.getAllByRole("heading", { level: 2 }).map((h) => h.textContent)).toEqual(["Widgets installés", "Livrés avec Berth"]);
  const [scale, lock] = [slider(), screen.getByRole("switch")];
  const first = screen.getByRole("region", { name: "Widgets installés" });
  expect(scale.compareDocumentPosition(lock) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(lock.compareDocumentPosition(first) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

test("a row says where its widget is shown, or what is wrong with its folder", () => {
  render(list({ barWidgets: ["aircraft", "music"] }, { tiles: [tile(1, "aircraft"), tile(2, "aircraft"), tile(3, "clock"), tile(4, "countdown")] }));
  const own = new Map(rows("Livrés avec Berth") as [string, string][]);
  expect(own.get("Avions")).toBe("2 tuiles · dans la barre");
  expect(own.get("Horloge")).toBe("1 tuile");
  expect(own.get("Musique")).toBe("Dans la barre");
  expect(own.get("Calendrier")).toBe("Pas affiché");
  expect(rows("Widgets installés")).toEqual([
    ["Compte à rebours", "1 tuile"],
    ["Brouillon", "widget.json n’est pas lisible."],
  ]);
  expect(screen.getByText("widget.json n’est pas lisible.").classList).toContain("berth-error");
});

test("a folder named as a widget of Berth has none of its tiles", () => {
  const clock = { ...(snapshot.external[0] as ExternalWidget), id: "clock", name: "clock" };
  render(list({}, { external: [clock], tiles: [tile(1, "clock")] }));
  expect(rows("Widgets installés")).toEqual([["clock", "Pas affiché"]]);
});

test("a row opens the widget's page", () => {
  render(list());
  fireEvent.click(screen.getByRole("button", { name: "Compte à rebours" }));
  fireEvent.click(screen.getByRole("button", { name: "Météo" }));
  expect(onOpen.mock.calls).toEqual([["external:countdown"], ["weather"]]);
});
