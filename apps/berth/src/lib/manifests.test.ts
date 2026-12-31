import { manifestFor, registry, type ExternalWidget } from "@berth/widgets";
import { expect, test } from "vitest";
import fixture from "../../../../crates/berth-core/tests/fixtures/snapshot.json";
import { externalIn, manifestIn, manifestsOf, sizesOf } from "./manifests";
import type { Snapshot } from "./snapshot";

const snapshot = fixture as Snapshot;
const [countdown, broken] = snapshot.external as [ExternalWidget, ExternalWidget];
const withExternal = (...external: ExternalWidget[]): Snapshot => ({ ...snapshot, external });

test("a built-in kind and an installed one are both found", () => {
  expect(manifestIn(snapshot, "clock")).toBe(manifestFor("clock"));
  const found = manifestIn(snapshot, "countdown");
  expect([found?.kind, found?.name, found?.sizes, found?.glyph]).toEqual(["countdown", "Compte à rebours", ["small", "wide"], "M4 4h16v16H4z"]);
  expect(found?.source(snapshot)).toBe("Par Camille");
});

test("an unknown kind and a widget in error have no manifest", () => {
  expect(manifestIn(snapshot, "notes")).toBeUndefined();
  expect(manifestIn(snapshot, broken.id)).toBeUndefined();
});

test("a folder named as a widget of Berth never takes its place", () => {
  const impostor = withExternal({ ...countdown, id: "clock" });
  expect(manifestIn(impostor, "clock")).toBe(manifestFor("clock"));
  expect(externalIn(impostor, "clock")).toBeUndefined();
});

test("the list holds Berth's widgets, then the installed ones without error", () => {
  expect(manifestsOf(snapshot).map((manifest) => manifest.kind)).toEqual([...registry.map((manifest) => manifest.kind), "countdown"]);
});

test("the sizes are in cells, an installed widget's its own", () => {
  const only = withExternal({ ...countdown, sizes: ["3x3", "4x3"] });
  expect(sizesOf(only, manifestFor("clock")!)).toEqual(["1x1", "2x1", "2x2"]);
  expect(sizesOf(only, manifestIn(only, "countdown")!)).toEqual(["3x3", "4x3"]);
});

test("a widget without icon nor author still has both lines of its menu header", () => {
  const plain = withExternal({ ...countdown, icon: null, author: null });
  expect(manifestIn(plain, "countdown")?.glyph).not.toBe("");
  expect(manifestIn(plain, "countdown")?.source(plain)).toBe("Widget installé");
});

test("the settings marked for the menu become its rows, with their value", () => {
  const settings: ExternalWidget["settings"] = [
    { id: "title", label: "Titre", menu: false, type: "text", default: "" },
    {
      id: "queue",
      label: "File classée",
      menu: true,
      type: "choice",
      default: "solo",
      options: [
        { value: "solo", label: "Solo/Duo" },
        { value: "flex", label: "Flex" },
      ],
    },
    { id: "on", label: "Alerte", menu: true, type: "toggle", default: false },
  ];
  const state = withExternal({ ...countdown, settings, values: { title: "", queue: "flex", on: true } });
  const set = (key: string, value: unknown) => ({ intent: "setExternal", widget: "countdown", key, value });
  expect(manifestIn(state, "countdown")?.menu?.(state)).toEqual([
    {
      type: "choice",
      label: "File classée",
      value: "flex",
      options: [
        { value: "solo", label: "Solo/Duo", run: set("queue", "solo") },
        { value: "flex", label: "Flex", run: set("queue", "flex") },
      ],
    },
    { type: "toggle", label: "Alerte", on: true, run: set("on", false) },
  ]);
});

test("a hidden setting has no row, and returns with the value it had", () => {
  const settings: ExternalWidget["settings"] = [{ id: "on", label: "Alerte", menu: true, type: "toggle", default: false }];
  const rows = (hidden: string[]) => {
    const state = withExternal({ ...countdown, settings, values: { on: true }, hidden });
    return manifestIn(state, "countdown")?.menu?.(state);
  };
  expect(rows(["on"])).toEqual([]);
  expect(rows([])).toMatchObject([{ label: "Alerte", on: true }]);
});
