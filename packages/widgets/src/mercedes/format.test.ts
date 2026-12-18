import { expect, test } from "vitest";
import { ageText, chargeLabel, endLine, isStale, kw, programLabel } from "./format";

const NOW = new Date(2026, 11, 18, 9, 42);
const ago = (minutes: number) => NOW.getTime() - minutes * 60_000;

test("the age reads in minutes, then in hours", () => {
  expect(ageText(ago(0), NOW)).toBe("à l'instant");
  expect(ageText(ago(0.9), NOW)).toBe("à l'instant");
  expect(ageText(ago(1), NOW)).toBe("il y a 1 min");
  expect(ageText(ago(2), NOW)).toBe("il y a 2 min");
  expect(ageText(ago(59), NOW)).toBe("il y a 59 min");
  expect(ageText(ago(60), NOW)).toBe("il y a 1 h");
  expect(ageText(ago(180), NOW)).toBe("il y a 3 h");
  expect(ageText(ago(200), NOW)).toBe("il y a 3 h");
});

test("past a day, the age reads in days", () => {
  expect(ageText(ago(23 * 60 + 59), NOW)).toBe("il y a 23 h");
  expect(ageText(ago(24 * 60), NOW)).toBe("il y a 1 j");
  expect(ageText(ago(47 * 60), NOW)).toBe("il y a 1 j");
  expect(ageText(ago(3 * 24 * 60 + 5), NOW)).toBe("il y a 3 j");
});

test("a measure from the future reads as just now", () => {
  expect(ageText(ago(-5), NOW)).toBe("à l'instant");
});

test("a reading is stale past 60 minutes", () => {
  expect(isStale(ago(3), NOW)).toBe(false);
  expect(isStale(ago(60), NOW)).toBe(false);
  expect(isStale(ago(61), NOW)).toBe(true);
  expect(isStale(ago(180), NOW)).toBe(true);
});

test("the power has one decimal and a comma", () => {
  expect(kw(10.4)).toBe("10,4 kW");
  expect(kw(11)).toBe("11,0 kW");
  expect(kw(7.36)).toBe("7,4 kW");
});

test("the end of the charge says when it is tomorrow", () => {
  expect(endLine({ endTime: "10:49", endDay: false })).toBe("Pleine à 10:49");
  expect(endLine({ endTime: "10:49", endDay: true })).toBe("Pleine demain à 10:49");
  expect(endLine({ endTime: null, endDay: false })).toBe("");
});

test("each charge has its label, none when unplugged or unknown", () => {
  expect(chargeLabel("charging")).toBe("En charge");
  expect(chargeLabel("done")).toBe("Charge terminée");
  expect(chargeLabel("paused")).toBe("Charge en pause");
  expect(chargeLabel("plugged")).toBe("Branchée");
  expect(chargeLabel("error")).toBe("Erreur de charge");
  expect(chargeLabel("unplugged")).toBeNull();
  expect(chargeLabel(null)).toBeNull();
});

test("each program has its label, a dash when unknown", () => {
  expect(programLabel("standard")).toBe("Standard");
  expect(programLabel("instant")).toBe("Immédiat");
  expect(programLabel("home")).toBe("Domicile");
  expect(programLabel("work")).toBe("Travail");
  expect(programLabel(null)).toBe("—");
});
