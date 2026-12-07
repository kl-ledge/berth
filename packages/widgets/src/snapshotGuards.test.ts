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
