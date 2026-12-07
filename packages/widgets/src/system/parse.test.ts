import { expect, test } from "vitest";
import { parseSystem } from "./parse";

test("parseSystem refuses a wrong shape", () => {
  expect(parseSystem({ cpu: "x" })).toBeNull();
  expect(parseSystem(undefined)).toBeNull();
  expect(parseSystem({ cpu: 1, cpuHistory: [], memUsed: 1, memTotal: 2, disk: { root: "C:" } })).toBeNull();
});

test("parseSystem accepts the published shape, with or without a first CPU reading", () => {
  const base = { cpuHistory: [1, 2], memUsed: 1, memTotal: 2, disk: { root: "C:", free: 1, total: 2 } };
  expect(parseSystem({ ...base, cpu: 12 })?.cpu).toBe(12);
  expect(parseSystem({ ...base, cpu: null })?.cpu).toBeNull();
  expect(parseSystem({ ...base, cpu: null, disk: null })?.disk).toBeNull();
});
