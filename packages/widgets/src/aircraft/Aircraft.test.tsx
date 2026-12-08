// @vitest-environment jsdom
import { cleanup, getDefaultNormalizer, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import type { WidgetSize } from "../snapshot";
import { Aircraft } from "./Aircraft";
import { aircraftManifest } from "./manifest";
import type { AircraftView, Plane } from "./parse";

const now = new Date(2026, 11, 8, 17, 0);
/** Keeps the narrow no-break space of « 11 300 », which Testing Library folds in the query only. */
const exact = { normalizer: getDefaultNormalizer({ collapseWhitespace: false }) };

const plane = (callsign: string, distanceKm: number, over: Partial<Plane> = {}): Plane => ({
  callsign,
  airline: "British Airways",
  origin: "Bruxelles",
  destination: "Londres",
  altitudeM: 11300,
  speedKmh: 880,
  track: 105,
  distanceKm,
  bearing: 40,
  ...over,
});

const sky: AircraftView = {
  state: "ready",
  radiusKm: 10,
  aircraft: [
    plane("BAW876", 2.4),
    plane("RYR4TK", 6.1, { airline: "Ryanair", origin: "Charleroi", destination: "Dublin" }),
    plane("EJU52QP", 8.7, { airline: "easyJet", origin: null, destination: null }),
    plane("DLH9AC", 9.4),
  ],
  total: 4,
};

function show(data: AircraftView | null, size: WidgetSize = "small") {
  return render(<Aircraft size={size} data={data} now={now} />);
}

afterEach(cleanup);

test.each(aircraftManifest.sizes)("renders the empty state in the %s size", (size) => {
  show(null, size);
  expect(screen.getByText("…")).toBeTruthy();
});

test("the manifest is in French and reads its entry", () => {
  expect(aircraftManifest.name).toBe("Avions");
  expect(aircraftManifest.parse?.({ state: "loading" })).toEqual({ state: "loading" });
});

test("small shows the nearest, its route on two lines and how many others", () => {
  show(sky);
  expect(screen.getByText("BAW876")).toBeTruthy();
  expect(screen.getByText("de Bruxelles")).toBeTruthy();
  expect(screen.getByText("vers Londres")).toBeTruthy();
  expect(screen.getByText("+3")).toBeTruthy();
  expect(screen.getByText("2,4 km")).toBeTruthy();
  expect(screen.getByText("11\u202f300 m", exact)).toBeTruthy();
});

test("small without a route shows the airline", () => {
  show({ ...sky, aircraft: [sky.aircraft[2]!], total: 1 });
  expect(screen.getByText("easyJet")).toBeTruthy();
  expect(screen.queryByText("+0")).toBeNull();
});

test("wide lists the three nearest with route, altitude, speed and airline", () => {
  show(sky, "wide");
  expect(screen.getByText("Au-dessus · 4 avions")).toBeTruthy();
  expect(screen.getByText("rayon 10 km")).toBeTruthy();
  expect(screen.getByText("Bruxelles → Londres")).toBeTruthy();
  expect(screen.getByText("Charleroi → Dublin")).toBeTruthy();
  expect(screen.getByText("11\u202f300 m · 880 km/h · British Airways", exact)).toBeTruthy();
  expect(screen.getByText("easyJet")).toBeTruthy();
  expect(screen.queryByText("DLH9AC")).toBeNull();
});

test("one aircraft is « 1 avion »", () => {
  show({ ...sky, aircraft: [sky.aircraft[0]!], total: 1 }, "wide");
  expect(screen.getByText("Au-dessus · 1 avion")).toBeTruthy();
});

test("large draws every aircraft on the radar and lists three", () => {
  show(sky, "large");
  const radar = screen.getByRole("img", { name: "Radar : 4 avions à moins de 10 km" });
  expect(radar.querySelectorAll("[data-plane]")).toHaveLength(4);
  expect(screen.queryByText("DLH9AC")).toBeNull();
  expect(screen.getAllByText("BAW876")).toHaveLength(2);
});

test("an empty sky says so", () => {
  show({ state: "ready", radiusKm: 10, aircraft: [], total: 0 }, "wide");
  expect(screen.getByText("Ciel dégagé")).toBeTruthy();
  expect(screen.getByText("Aucun avion à moins de 10 km")).toBeTruthy();
});

test("unset asks for a position", () => {
  show({ state: "unset" });
  expect(screen.getByText("Position non réglée")).toBeTruthy();
  expect(screen.getByText("Lieu Météo ou aircraft.json")).toBeTruthy();
});

test("unavailable says when it tries again", () => {
  show({ state: "unavailable", retryAtMs: now.getTime() + 5 * 60_000 }, "large");
  expect(screen.getByText("Widget indisponible")).toBeTruthy();
  expect(screen.getByText("Nouvel essai dans 5\u00a0min", exact)).toBeTruthy();
});
