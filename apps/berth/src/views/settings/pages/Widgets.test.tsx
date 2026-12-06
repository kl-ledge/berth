// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Place } from "../../../lib/snapshot";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Widgets } from "./Widgets";

const place = (name: string, region: string): Place => ({ name, region, latitude: 48.85, longitude: 2.35 });
const PARIS = [
  place("Paris", "Île-de-France"),
  place("Paris", "Texas"),
  place("Paris", "Tennessee"),
  place("Paris", "Ontario"),
  place("Paris", "Kentucky"),
  place("Paris", "Arkansas"),
];

beforeEach(() => {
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
const search = () => screen.getByRole("textbox", { name: "Ville de la météo" });

test("widget scale sends set_widget_pct with the slider value", async () => {
  render(<Widgets settings={settingsWith()} />);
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
  const { rerender } = render(<Widgets settings={settingsWith({ widgetPct: 100 })} />);
  rerender(<Widgets settings={settingsWith({ widgetPct: 135 })} />);
  expect((slider() as HTMLInputElement).value).toBe("135");
  expect(screen.getByText("135 %")).toBeTruthy();
});

test("lock switch reflects the snapshot and sends set_locked", () => {
  const { rerender } = render(<Widgets settings={settingsWith({ locked: false })} />);
  const lock = screen.getByRole("switch", { name: "Verrouiller la disposition" });
  expect(lock.getAttribute("aria-checked")).toBe("false");
  expect(screen.getByText("Les widgets ne se déplacent plus à la souris.")).toBeTruthy();
  fireEvent.click(lock);
  expect(callsTo("set_locked")).toEqual([{ locked: true }]);
  rerender(<Widgets settings={settingsWith({ locked: true })} />);
  expect(screen.getByRole("switch", { name: "Verrouiller la disposition" }).getAttribute("aria-checked")).toBe("true");
});

test("city search debounces, lists results, sets the place", async () => {
  invoke.mockImplementation((name: string) => Promise.resolve(name === "weather_search" ? PARIS : undefined));
  render(<Widgets settings={settingsWith()} />);
  fireEvent.change(search(), { target: { value: "Pa" } });
  await wait(200);
  fireEvent.change(search(), { target: { value: "Paris" } });
  await wait(299);
  expect(callsTo("weather_search")).toEqual([]);
  await wait(1);
  expect(callsTo("weather_search")).toEqual([{ query: "Paris" }]);
  const results = screen.getAllByRole("button", { name: /^Paris, / });
  expect(results.map((r) => r.textContent)).toEqual([
    "Paris, Île-de-France",
    "Paris, Texas",
    "Paris, Tennessee",
    "Paris, Ontario",
    "Paris, Kentucky",
  ]);
  fireEvent.click(results[1] as HTMLElement);
  expect(callsTo("weather_set_place")).toEqual([{ place: PARIS[1] }]);
  expect(screen.queryAllByRole("button", { name: /^Paris, / })).toEqual([]);
});

test("a stale search answer is dropped once a newer query is typed", async () => {
  let answerOld: (places: Place[]) => void = () => undefined;
  invoke.mockImplementation((name: string, args?: { query: string }) => {
    if (name !== "weather_search") return Promise.resolve(undefined);
    if (args?.query === "Pa") return new Promise<Place[]>((resolve) => (answerOld = resolve));
    return Promise.resolve([place("Lyon", "Auvergne-Rhône-Alpes")]);
  });
  render(<Widgets settings={settingsWith()} />);
  fireEvent.change(search(), { target: { value: "Pa" } });
  await wait(300);
  fireEvent.change(search(), { target: { value: "Lyon" } });
  await wait(300);
  await act(async () => answerOld(PARIS));
  expect(screen.getAllByRole("button", { name: /, / }).map((r) => r.textContent)).toEqual(["Lyon, Auvergne-Rhône-Alpes"]);
});

test("no result and offline have their own messages", async () => {
  invoke.mockImplementation((name: string, args?: { query: string }) => {
    if (name !== "weather_search") return Promise.resolve(undefined);
    return args?.query === "Zzz" ? Promise.resolve([]) : Promise.reject("offline");
  });
  render(<Widgets settings={settingsWith()} />);
  fireEvent.change(search(), { target: { value: "Zzz" } });
  await wait(300);
  expect(screen.getByText("Aucune ville trouvée")).toBeTruthy();
  expect(screen.queryByText("Recherche impossible hors ligne")).toBeNull();
  fireEvent.change(search(), { target: { value: "Paris" } });
  await wait(300);
  expect(screen.getByText("Recherche impossible hors ligne")).toBeTruthy();
  expect(screen.queryByText("Aucune ville trouvée")).toBeNull();
  fireEvent.change(search(), { target: { value: " " } });
  await wait(300);
  expect(screen.queryByText("Recherche impossible hors ligne")).toBeNull();
  expect(callsTo("weather_search")).toHaveLength(2);
});

test("the current city is shown with Retirer, which clears it", () => {
  render(<Widgets settings={settingsWith({ place: place("Lyon", "Auvergne-Rhône-Alpes") })} />);
  expect(screen.getByText("Lyon, Auvergne-Rhône-Alpes")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Retirer" }));
  expect(callsTo("weather_set_place")).toEqual([{ place: null }]);
});

test("add buttons send widget_add; a refusal shows the no-room message", async () => {
  invoke.mockImplementation((name: string, args?: { kind: string }) =>
    name === "widget_add" && args?.kind === "weather" ? Promise.reject("noRoom") : Promise.resolve(7),
  );
  render(<Widgets settings={settingsWith()} />);
  const clock = screen.getByRole("group", { name: "Horloge" });
  expect(within(clock).getByText(/L’heure à aiguilles/)).toBeTruthy();
  fireEvent.click(within(clock).getByRole("button", { name: "Petite" }));
  expect(callsTo("widget_add")).toEqual([{ kind: "clock", size: "small" }]);
  const weather = screen.getByRole("group", { name: "Météo" });
  await act(async () => fireEvent.click(within(weather).getByRole("button", { name: "Grande" })));
  expect(callsTo("widget_add")).toEqual([
    { kind: "clock", size: "small" },
    { kind: "weather", size: "large" },
  ]);
  expect(within(weather).getByText("Pas de place sur l'écran principal")).toBeTruthy();
  expect(within(clock).queryByText("Pas de place sur l'écran principal")).toBeNull();
  for (const name of ["Horloge", "Météo", "Musique", "Calendrier"]) {
    const row = screen.getByRole("group", { name });
    expect(within(row).getAllByRole("button").map((b) => b.textContent)).toEqual(["Petite", "Large", "Grande"]);
  }
});
