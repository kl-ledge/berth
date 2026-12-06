import { expect, test } from "vitest";
import fixture from "../../../../crates/berth-core/tests/fixtures/snapshot.json";
import { isSnapshot } from "./snapshot";

test("the Rust fixture is a valid Snapshot", () => {
  expect(isSnapshot(fixture)).toBe(true);
  expect(fixture.tiles).toHaveLength(5);
});

test("isSnapshot rejects a tile with an unknown size", () => {
  const bad = { ...fixture, tiles: [{ ...fixture.tiles[0], size: "huge" }] };
  expect(isSnapshot(bad)).toBe(false);
});

test("isSnapshot rejects non-objects and missing parts", () => {
  expect(isSnapshot(null)).toBe(false);
  expect(isSnapshot({ ...fixture, settings: undefined })).toBe(false);
});

const forecast = {
  temperature: 12,
  sky: "partlyCloudy",
  todayMin: 7,
  todayMax: 13,
  days: [{ weekday: 0, min: 6, max: 11, sky: "rain" }],
  fetchedAtMs: 1,
};

test("isSnapshot accepts the four weather states", () => {
  for (const weather of [
    { state: "unset" },
    { state: "loading", place: "Paris" },
    { state: "ready", place: "Paris", forecast, stale: true },
    { state: "unavailable", place: "Paris" },
  ]) {
    expect(isSnapshot({ ...fixture, weather })).toBe(true);
  }
});

test("isSnapshot rejects a malformed weather state", () => {
  for (const weather of [
    { state: "sunny" },
    { state: "loading" },
    { state: "ready", place: "Paris", stale: false },
    { state: "ready", place: "Paris", forecast: { ...forecast, sky: "hail" }, stale: false },
    { state: "ready", place: "Paris", forecast: { ...forecast, days: [{ weekday: 0 }] }, stale: false },
  ]) {
    expect(isSnapshot({ ...fixture, weather })).toBe(false);
  }
});

test("isSnapshot accepts no media and a media state with or without art", () => {
  const media = { title: "T", artist: "A", playing: true, positionMs: 1, durationMs: 2, artId: null };
  expect(isSnapshot({ ...fixture, media: null })).toBe(true);
  expect(isSnapshot({ ...fixture, media })).toBe(true);
  expect(isSnapshot({ ...fixture, media: { ...media, artId: "9f2c" } })).toBe(true);
});

test("isSnapshot rejects a malformed media state", () => {
  const media = { title: "T", artist: "A", playing: true, positionMs: 1, durationMs: 2, artId: null };
  for (const bad of [{}, { ...media, title: 1 }, { ...media, playing: "yes" }, { ...media, positionMs: null }, { ...media, artId: 3 }]) {
    expect(isSnapshot({ ...fixture, media: bad })).toBe(false);
  }
});
