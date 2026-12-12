import { expect, test } from "vitest";
import { decimal, queueLabel, rankLabel, seenLabel, tierLabel } from "./format";

test("tiers are in French, an unknown one comes back as received", () => {
  const all = ["IRON", "BRONZE", "SILVER", "GOLD", "PLATINUM", "EMERALD", "DIAMOND", "MASTER", "GRANDMASTER", "CHALLENGER"];
  expect(all.map(tierLabel)).toEqual(["Fer", "Bronze", "Argent", "Or", "Platine", "Émeraude", "Diamant", "Maître", "Grand Maître", "Challenger"]);
  expect(tierLabel("WOOD")).toBe("WOOD");
});

test("the rank shows the division, the apex tiers the tier alone, none reads Non classé", () => {
  expect(rankLabel({ tier: "PLATINUM", division: "II" })).toBe("Platine II");
  expect(rankLabel({ tier: "MASTER", division: null })).toBe("Maître");
  expect(rankLabel({ tier: "GRANDMASTER", division: "NA" })).toBe("Grand Maître");
  expect(rankLabel({ tier: "CHALLENGER", division: "NA" })).toBe("Challenger");
  expect(rankLabel(null)).toBe("Non classé");
  expect(rankLabel({ tier: "", division: null })).toBe("Non classé");
  expect(rankLabel({ tier: "NONE", division: "NA" })).toBe("Non classé");
});

test("queues have a short name", () => {
  expect([420, 440, 450, 400, 430, 490].map(queueLabel)).toEqual(["Solo", "Flex", "ARAM", "Normale", "Normale", "Normale"]);
  expect([2400, 480, 1700].map(queueLabel)).toEqual(["ARAM", "Normale", "Arena"]);
  expect(queueLabel(9999)).toBe("Autre");
});

test("the last sight is told as today, yesterday or a date", () => {
  const now = new Date(2026, 11, 8, 9, 5);
  expect(seenLabel(new Date(2026, 11, 8, 7, 3).getTime(), now)).toBe("Vu à 07:03");
  expect(seenLabel(new Date(2026, 11, 7, 23, 10).getTime(), now)).toBe("Vu hier à 23:10");
  expect(seenLabel(new Date(2026, 11, 3, 23, 10).getTime(), now)).toBe("Vu le 3 déc.");
});

test("decimals use a French comma", () => {
  expect(decimal(3.44)).toBe("3,4");
  expect(decimal(7)).toBe("7,0");
});
