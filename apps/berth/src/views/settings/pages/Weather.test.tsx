// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Place } from "../../../lib/snapshot";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Weather } from "./Weather";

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
const search = () => screen.getByRole("textbox", { name: "Ville de la météo" });

test("city search debounces, lists results, sets the place", async () => {
  invoke.mockImplementation((name: string) => Promise.resolve(name === "weather_search" ? PARIS : undefined));
  render(<Weather settings={settingsWith()} />);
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
    return Promise.resolve([place("Bordeaux", "Nouvelle-Aquitaine")]);
  });
  render(<Weather settings={settingsWith()} />);
  fireEvent.change(search(), { target: { value: "Pa" } });
  await wait(300);
  fireEvent.change(search(), { target: { value: "Bordeaux" } });
  await wait(300);
  await act(async () => answerOld(PARIS));
  expect(screen.getAllByRole("button", { name: /, / }).map((r) => r.textContent)).toEqual(["Bordeaux, Nouvelle-Aquitaine"]);
});

test("no result and offline have their own messages", async () => {
  invoke.mockImplementation((name: string, args?: { query: string }) => {
    if (name !== "weather_search") return Promise.resolve(undefined);
    return args?.query === "Zzz" ? Promise.resolve([]) : Promise.reject("offline");
  });
  render(<Weather settings={settingsWith()} />);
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
  render(<Weather settings={settingsWith({ place: place("Bordeaux", "Nouvelle-Aquitaine") })} />);
  expect(screen.getByText("Bordeaux, Nouvelle-Aquitaine")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Retirer" }));
  expect(callsTo("weather_set_place")).toEqual([{ place: null }]);
});

test("it is a titled section of the Widgets page, and lights its card only when targeted", () => {
  const { container, rerender } = render(<Weather settings={settingsWith()} />);
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Météo");
  expect(container.querySelector('[data-section="weather"]')).not.toBeNull();
  expect(container.querySelector(".berth-crumb")).toBeNull();
  expect(container.querySelector("[data-target]")).toBeNull();
  rerender(<Weather settings={settingsWith()} target />);
  const targets = container.querySelectorAll("[data-target]");
  expect(targets).toHaveLength(1);
  expect(targets[0]?.contains(search())).toBe(true);
});
