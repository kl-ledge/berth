import { expect, test } from "vitest";
import { parseNetwork } from "./parse";

test("parseNetwork refuses a wrong shape", () => {
  expect(parseNetwork({ link: "x" })).toBeNull();
  expect(parseNetwork(null)).toBeNull();
  expect(parseNetwork({ link: "tin", name: null, down: 1, up: 1, downHistory: [], upHistory: [] })).toBeNull();
});

test("parseNetwork accepts the published shape", () => {
  const raw = { link: "wifi", name: "Maison", down: 1, up: 2, downHistory: [1], upHistory: [2] };
  expect(parseNetwork(raw)?.name).toBe("Maison");
  expect(parseNetwork({ ...raw, name: null })?.name).toBeNull();
});
