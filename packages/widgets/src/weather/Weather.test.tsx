// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext } from "../actions";
import type { Forecast, WeatherView, WidgetSize } from "../snapshot";
import { Weather } from "./Weather";

const now = new Date(2026, 11, 6, 14, 32);

const forecast: Forecast = {
  temperature: 12,
  sky: "partlyCloudy",
  todayMin: 7,
  todayMax: 13,
  days: [
    { weekday: 0, min: 6, max: 11, sky: "rain" },
    { weekday: 1, min: 4, max: 9, sky: "cloudy" },
    { weekday: 2, min: 5, max: 10, sky: "clear" },
    { weekday: 3, min: 7, max: 13, sky: "showers" },
    { weekday: 4, min: 8, max: 14, sky: "fog" },
  ],
  fetchedAtMs: 0,
};

const ready = (stale = false): WeatherView => ({ state: "ready", place: "Paris", forecast, stale });

function show(data: WeatherView, size: WidgetSize = "small") {
  return render(<Weather size={size} data={data} now={now} />);
}

afterEach(cleanup);

test("unset invites to choose a city", () => {
  const openWidgetSettings = vi.fn();
  render(
    <WidgetActionsContext.Provider
      value={{ openWidgetSettings, mediaCommand: () => undefined, mediaArt: () => Promise.resolve(null), send: () => Promise.resolve(null) }}
    >
      <Weather size="small" data={{ state: "unset" }} now={now} />
    </WidgetActionsContext.Provider>,
  );
  fireEvent.click(screen.getByRole("button", { name: "Choisir une ville" }));
  expect(openWidgetSettings).toHaveBeenCalledOnce();
});

test("ready shows the city, the temperature and the sky", () => {
  show(ready());
  expect(screen.getByText("Paris")).toBeTruthy();
  expect(screen.getByText("12°")).toBeTruthy();
  expect(screen.getByText("Éclaircies")).toBeTruthy();
});

test("stale says offline and keeps the temperature", () => {
  show(ready(true), "wide");
  expect(screen.getByText("Hors ligne")).toBeTruthy();
  expect(screen.queryByText("Paris")).toBeNull();
  expect(screen.getByText("12°")).toBeTruthy();
});

test("unavailable has a message, no temperature", () => {
  show({ state: "unavailable", place: "Paris" }, "large");
  expect(screen.getByText("Météo indisponible")).toBeTruthy();
  expect(screen.queryByText(/°/)).toBeNull();
});

test("loading shows the city and an ellipsis instead of the temperature", () => {
  show({ state: "loading", place: "Paris" }, "wide");
  expect(screen.getByText("Paris")).toBeTruthy();
  expect(screen.getByText("…")).toBeTruthy();
  expect(screen.queryByText(/°/)).toBeNull();
});

test("wide lists three days, large lists five", () => {
  show(ready(), "wide");
  expect(screen.getByText("lun.")).toBeTruthy();
  expect(screen.getByText("mer.")).toBeTruthy();
  expect(screen.queryByText("jeu.")).toBeNull();
  cleanup();
  show(ready(), "large");
  for (const day of ["lun.", "mar.", "mer.", "jeu.", "ven."]) {
    expect(screen.getByText(day)).toBeTruthy();
  }
  expect(screen.getByText("min. 7° · max. 13°")).toBeTruthy();
});

test("small lists no days", () => {
  show(ready(), "small");
  expect(screen.queryByText("lun.")).toBeNull();
});

test("icon is labelled with the sky", () => {
  show(ready(), "small");
  expect(screen.getByRole("img", { name: "Éclaircies" })).toBeTruthy();
});

test("a very long city name does not overflow", () => {
  const place = "Saint-Rémy-en-Bouzemont-Saint-Genest-et-Isson";
  show({ ...ready(), place } as WeatherView, "small");
  const city = screen.getByText(place);
  expect(city.classList.contains("berth-ellipsis")).toBe(true);
  expect(city.getAttribute("title")).toBe(place);
});

test("each min–max bar is marked as a track, for its edge without a background", () => {
  show(ready(), "large");
  expect(document.querySelectorAll(".berth-track")).toHaveLength(5);
});
