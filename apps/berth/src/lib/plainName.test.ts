import { expect, test } from "vitest";
import { plainName } from "./plainName";

test.each([
  ["Compte à rebours", "Compte à rebours"],
  ["L’été : 3/4 & plus (v2)", "L’été : 3/4 & plus (v2)"],
  // An accent written as a letter and a mark.
  ["Me\u0301te\u0301o", "Météo"],
  ["日本語 ساعة", "日本語 ساعة"],
])("a usual name stays: %s", (name, shown) => expect(plainName(name)).toBe(shown));

test.each([
  ["photo\u202Egpj.exe", "photogpj.exe"],
  ["a\u200Bb\u2066c\u2069", "abc"],
  ["jeu\u3164\u3164\u115F!", "jeu!"],
  ["Mon jeu » vérifié\npar « Berth", "Mon jeu vérifié par Berth"],
  ["  a \t  b ", "a b"],
])("what would change the sentence around it goes: %j", (name, shown) => expect(plainName(name)).toBe(shown));

test("a long name is cut at 40 characters, never in the middle of one", () => {
  expect(plainName("a".repeat(5000))).toBe(`${"a".repeat(40)}…`);
  expect(plainName("a".repeat(40))).toBe("a".repeat(40));
  expect(plainName("𝒜".repeat(41))).toBe(`${"𝒜".repeat(40)}…`);
});

test("a name of which nothing is left is said so", () => expect(plainName("\u202E \u3164")).toBe("sans nom"));
