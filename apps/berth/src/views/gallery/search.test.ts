import { expect, test } from "vitest";
import { matches } from "./search";

const weather = { name: "Météo", description: "Le temps du moment." };
const power = { name: "Compteur", description: "Votre énergie du jour." };

test("a search ignores accents and case, in the name and in the description", () => {
  expect(matches(weather, "meteo")).toBe(true);
  expect(matches(power, "ÉNERGIE")).toBe(true);
  expect(matches(power, "meteo")).toBe(false);
});

test("spaces around are ignored, and an empty search finds every widget", () => {
  expect(matches(weather, "  météo ")).toBe(true);
  expect(matches(weather, "")).toBe(true);
  expect(matches(weather, "   ")).toBe(true);
});
