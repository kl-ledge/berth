import { expect, test } from "vitest";
import fixture from "../../../crates/berth-core/tests/fixtures/snapshot.json";
import { isSnapshot } from "./snapshotGuards";

const good = {
  id: "countdown",
  name: "Compte à rebours",
  description: "Les jours.",
  version: null,
  author: null,
  icon: null,
  sizes: ["1x1", "1x4"],
  settings: [{ id: "on", label: "Actif", menu: true, type: "toggle", default: false }],
  values: { on: false },
  error: null,
  revision: 1,
};
const withExternal = (external: unknown) => ({ ...fixture, external });

test("the fixture's installed widgets pass the check", () => {
  expect(isSnapshot(fixture)).toBe(true);
  expect(fixture.external.map((widget) => widget.id)).toEqual(["countdown", "Brouillon"]);
});

test("the installed widgets are required and each needs its id", () => {
  expect(isSnapshot(withExternal([good]))).toBe(true);
  expect(isSnapshot(withExternal(undefined))).toBe(false);
  const anonymous: Partial<typeof good> = { ...good };
  delete anonymous.id;
  expect(isSnapshot(withExternal([anonymous]))).toBe(false);
});

test("a malformed installed widget fails the check", () => {
  const setting = good.settings[0]!;
  for (const over of [
    { sizes: ["huge"] },
    { sizes: ["small"] },
    { revision: "1" },
    { values: null },
    { error: undefined },
    { settings: [{ ...setting, type: "secret" }] },
    { settings: [{ ...setting, type: "choice" }] },
  ]) {
    expect(isSnapshot(withExternal([{ ...good, ...over }]))).toBe(false);
  }
});
