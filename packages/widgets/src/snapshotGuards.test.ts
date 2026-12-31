import { expect, test } from "vitest";
import fixture from "../../../crates/berth-core/tests/fixtures/snapshot.json";
import { isSnapshot } from "./snapshotGuards";

test("a tile of a kind the registry does not know still passes the check", () => {
  const snap = structuredClone(fixture);
  snap.tiles[0]!.kind = "notes";
  expect(isSnapshot(snap)).toBe(true);
});

test("a tile needs its sizes in cells and whether it can be resized", () => {
  const good = { id: 1, kind: "clock", size: "1x4", sizes: ["1x1", "1x4"], canGrow: ["1x1"], resizable: true };
  const check = (tile: object) => isSnapshot({ ...fixture, external: [], tiles: [tile] });
  expect(check(good)).toBe(true);
  for (const over of [
    { size: "wide" },
    { size: "9x1" },
    { sizes: undefined },
    { sizes: ["small"] },
    { canGrow: ["wide"] },
    { resizable: undefined },
    { resizable: "yes" },
  ]) {
    expect(check({ ...good, ...over })).toBe(false);
  }
});

test("widgets must be an object; what it holds is each widget's business", () => {
  expect(isSnapshot({ ...fixture, widgets: { system: { cpu: "x" } } })).toBe(true);
  expect(isSnapshot({ ...fixture, widgets: null })).toBe(false);
  expect(isSnapshot({ ...fixture, widgets: [] })).toBe(false);
});

test("the snapshot has no windows section any more", () => {
  expect("windows" in fixture).toBe(false);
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

test("the mercedes settings are required, with a known session and well-formed cars", () => {
  const without = structuredClone(fixture) as { settings: { mercedes?: unknown } };
  delete without.settings.mercedes;
  expect(isSnapshot(without)).toBe(false);
  const mercedes = { email: "a@b.c", cars: [{ fin: "F1", name: "EQA" }], car: "F1", session: "active" };
  const withMercedes = (over: object) => ({ ...fixture, settings: { ...fixture.settings, mercedes: { ...mercedes, ...over } } });
  for (const session of ["none", "active", "refused"]) expect(isSnapshot(withMercedes({ session }))).toBe(true);
  expect(isSnapshot(withMercedes({ session: "gone" }))).toBe(false);
  expect(isSnapshot(withMercedes({ cars: [{ fin: "F1" }] }))).toBe(false);
});

test("an app slot must say whether it asks for attention and whether it is the UAC prompt", () => {
  for (const field of ["attention", "prompt"]) {
    const snap = structuredClone(fixture) as { dock: { items: Record<string, unknown>[] } };
    const app = snap.dock.items.find((i) => i.kind === "app")!;
    expect(isSnapshot(snap)).toBe(true);
    delete app[field];
    expect(isSnapshot(snap)).toBe(false);
  }
});

test("the docks' own lists are required, each with a monitor and well-formed slots", () => {
  const withScreens = (screens: unknown) => ({ ...fixture, dock: { ...fixture.dock, screens } });
  const { items } = fixture.dock;
  expect(isSnapshot(withScreens([]))).toBe(true);
  expect(isSnapshot(withScreens([{ monitor: "two", items }]))).toBe(true);
  expect(isSnapshot(withScreens(undefined))).toBe(false);
  expect(isSnapshot(withScreens([{ items }]))).toBe(false);
  expect(isSnapshot(withScreens([{ monitor: "two", items: [{ kind: "app" }] }]))).toBe(false);
});
