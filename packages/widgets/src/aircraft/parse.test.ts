import { expect, test } from "vitest";
import { parseAircraft } from "./parse";

const plane = {
  callsign: "BAW876",
  airline: "British Airways",
  origin: "Bruxelles",
  destination: "Londres",
  altitudeM: 11300,
  speedKmh: 880,
  track: 105,
  distanceKm: 2.4,
  bearing: 40,
};

test("a ready view is read with its aircraft", () => {
  const raw = { state: "ready", radiusKm: 10, aircraft: [plane], total: 4 };
  expect(parseAircraft(raw)).toEqual(raw);
});

test("optional fields may be null", () => {
  const bare = { ...plane, airline: null, origin: null, destination: null, speedKmh: null, track: null };
  const raw = { state: "ready", radiusKm: 10, aircraft: [bare], total: 1 };
  expect(parseAircraft(raw)).toEqual(raw);
});

test("unset, loading and unavailable are read", () => {
  expect(parseAircraft({ state: "unset" })).toEqual({ state: "unset" });
  expect(parseAircraft({ state: "loading" })).toEqual({ state: "loading" });
  expect(parseAircraft({ state: "unavailable", retryAtMs: 5 })).toEqual({ state: "unavailable", retryAtMs: 5 });
});

test("anything else is null", () => {
  expect(parseAircraft(undefined)).toBeNull();
  expect(parseAircraft({})).toBeNull();
  expect(parseAircraft({ state: "flying" })).toBeNull();
  expect(parseAircraft({ state: "unavailable" })).toBeNull();
  expect(parseAircraft({ state: "ready", radiusKm: 10, aircraft: "x", total: 1 })).toBeNull();
  expect(parseAircraft({ state: "ready", radiusKm: 10, aircraft: [{ ...plane, altitudeM: "high" }], total: 1 })).toBeNull();
  expect(parseAircraft({ state: "ready", radiusKm: 10, aircraft: [{ ...plane, origin: 3 }], total: 1 })).toBeNull();
});

test("unknown keys are dropped", () => {
  const raw = { state: "ready", radiusKm: 10, aircraft: [{ ...plane, extra: 1 }], total: 1, extra: true };
  expect(parseAircraft(raw)).toEqual({ state: "ready", radiusKm: 10, aircraft: [plane], total: 1 });
});
