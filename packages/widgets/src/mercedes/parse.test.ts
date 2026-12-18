import { expect, test } from "vitest";
import { parseMercedes } from "./parse";

/** A charging view as the Rust `MercedesView` serialises it. */
const charging = {
  state: "ready",
  car: "EQA 250+",
  soc: 72,
  charge: "charging",
  powerKw: 10.4,
  endTime: "10:49",
  endDay: false,
  rangeKm: 298,
  limit: 100,
  program: "work",
  preheat: "off",
  preheatAvailable: true,
  measuredAt: 1_797_500_000_000,
  fetchedAt: 1_797_500_060_000,
};

test("a full charging view parses as is", () => {
  expect(parseMercedes(charging)).toEqual(charging);
});

test("the unset view, as the source first publishes it, parses", () => {
  const unset = {
    state: "unset",
    car: "Mercedes",
    soc: null,
    charge: null,
    powerKw: null,
    endTime: null,
    endDay: false,
    rangeKm: null,
    limit: null,
    program: null,
    preheat: null,
    preheatAvailable: false,
    measuredAt: null,
    fetchedAt: null,
  };
  expect(parseMercedes(unset)).toEqual(unset);
});

test("a minimal unset view parses, its absent fields read as empty", () => {
  expect(parseMercedes({ state: "unset", car: "Mercedes" })).toEqual({
    state: "unset",
    car: "Mercedes",
    soc: null,
    charge: null,
    powerKw: null,
    endTime: null,
    endDay: false,
    rangeKm: null,
    limit: null,
    program: null,
    preheat: null,
    preheatAvailable: false,
    measuredAt: null,
    fetchedAt: null,
  });
});

test("a wrong value is refused", () => {
  expect(parseMercedes({ ...charging, charge: "full" })).toBeNull();
  expect(parseMercedes({ ...charging, state: "offline" })).toBeNull();
  expect(parseMercedes({ ...charging, program: "eco" })).toBeNull();
  expect(parseMercedes({ ...charging, preheat: "warm" })).toBeNull();
  expect(parseMercedes({ ...charging, soc: "72" })).toBeNull();
  expect(parseMercedes({ ...charging, endDay: null })).toBeNull();
  expect(parseMercedes({ ...charging, car: 3 })).toBeNull();
  expect(parseMercedes({ ...charging, measuredAt: Number.NaN })).toBeNull();
});

test("anything but a view is refused", () => {
  expect(parseMercedes(null)).toBeNull();
  expect(parseMercedes(undefined)).toBeNull();
  expect(parseMercedes("ready")).toBeNull();
  expect(parseMercedes({ car: "EQA 250+" })).toBeNull();
});
