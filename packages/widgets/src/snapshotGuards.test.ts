import { expect, test } from "vitest";
import fixture from "../../../crates/berth-core/tests/fixtures/snapshot.json";
import { isSnapshot } from "./snapshotGuards";

test("a tile of a kind the registry does not know still passes the check", () => {
  const snap = structuredClone(fixture);
  snap.tiles[0]!.kind = "notes";
  expect(isSnapshot(snap)).toBe(true);
});

test("widgets must be an object; what it holds is each widget's business", () => {
  expect(isSnapshot({ ...fixture, widgets: { system: { cpu: "x" } } })).toBe(true);
  expect(isSnapshot({ ...fixture, widgets: null })).toBe(false);
  expect(isSnapshot({ ...fixture, widgets: [] })).toBe(false);
});

test("the five thirds are known place names", () => {
  const taken = ["firstThird", "middleThird", "lastThird", "firstTwoThirds", "lastTwoThirds"];
  expect(isSnapshot({ ...fixture, windows: { taken } })).toBe(true);
  expect(isSnapshot({ ...fixture, windows: { taken: ["secondThird"] } })).toBe(false);
});

test("the top and bottom halves are known place names", () => {
  expect(isSnapshot({ ...fixture, windows: { taken: ["topHalf", "bottomHalf"] } })).toBe(true);
  expect(isSnapshot({ ...fixture, windows: { taken: ["leftThird"] } })).toBe(false);
});

test("the six update states pass the check", () => {
  for (const update of [
    { state: "idle" },
    { state: "checking" },
    { state: "upToDate" },
    { state: "downloading", version: "0.3.0" },
    { state: "ready", version: "0.3.0" },
    { state: "failed" },
  ]) {
    expect(isSnapshot({ ...fixture, update })).toBe(true);
  }
});

test("a missing or malformed update state fails the check", () => {
  expect(isSnapshot({ ...fixture, update: undefined })).toBe(false);
  expect(isSnapshot({ ...fixture, update: { state: "ready" } })).toBe(false);
  expect(isSnapshot({ ...fixture, update: { state: "installing" } })).toBe(false);
});

test("the lol settings are required, and the queue must be a known one", () => {
  const without = structuredClone(fixture) as { settings: { lol?: unknown } };
  delete without.settings.lol;
  expect(isSnapshot(without)).toBe(false);
  for (const queue of ["solo", "flex"]) {
    expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, lol: { queue } } })).toBe(true);
  }
  expect(isSnapshot({ ...fixture, settings: { ...fixture.settings, lol: { queue: "aram" } } })).toBe(false);
});
