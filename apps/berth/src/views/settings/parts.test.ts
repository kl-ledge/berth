import { describe, expect, it } from "vitest";
import type { ExternalWidget } from "../../lib/snapshot";
import { normalize, PARTS, searchParts, searchWidgets } from "./parts";

const ALL = ["appearance", "topbar", "dock", "widgets", "weather", "aircraft", "lol", "mercedes", "windows", "general", "about"];

describe("parts", () => {
  it("normalize folds case and accents", () => {
    expect(normalize("Météo À propos")).toBe("meteo a propos");
  });

  it("a blank query lists every page in order", () => {
    expect(searchParts("")).toEqual(ALL);
    expect(searchParts("   ")).toEqual(ALL);
  });

  it.each([
    ["dock", ["dock"]],
    ["couleur", ["appearance"]],
    ["sans fond", ["appearance"]],
    ["démarrage", ["general"]],
    ["demarrage", ["general"]],
    ["meteo", ["weather"]],
    ["ville", ["weather"]],
    ["taille", ["topbar", "dock", "widgets"]],
    ["widgets", ["widgets"]],
    ["MARGE", ["windows"]],
    ["dock taille", ["dock"]],
    ["xyz", []],
  ])("search finds parts by label and keywords, with or without accents: %s", (query, expected) => {
    expect(searchParts(query)).toEqual(expected);
  });

  it("the widgets' options are the four searchable pages under Widgets", () => {
    expect(PARTS.filter((p) => p.configuration).map((p) => p.page)).toEqual(["weather", "aircraft", "lol", "mercedes"]);
    expect(PARTS.map((p) => p.page)).toEqual(ALL);
  });
});

describe("searchWidgets", () => {
  const installed = [
    { id: "clock", name: "Ma pendule", settings: [] },
    { id: "casse", name: "casse", error: "view.js est absent.", settings: [] },
  ] as unknown as ExternalWidget[];

  it.each([
    ["HORLOGE", ["clock"]],
    ["reseau", ["network"]],
    ["pendule", ["external:clock"]],
    ["casse", ["external:casse"]],
    ["", []],
    ["xyz", []],
  ])("finds a widget by its name, whatever its settings: %s", (query, expected) => {
    expect(searchWidgets(query, installed)).toEqual(expected);
  });
});
