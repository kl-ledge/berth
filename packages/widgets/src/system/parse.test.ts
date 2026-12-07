import { expect, test } from "vitest";
import { parseSystem } from "./parse";

test("parseSystem refuses a wrong shape", () => {
  expect(parseSystem({ cpu: "x" })).toBeNull();
  expect(parseSystem(undefined)).toBeNull();
  expect(parseSystem({ cpu: 1, cpuHistory: [], memUsed: 1, memTotal: 2, disks: [{ root: "C:" }] })).toBeNull();
  expect(parseSystem({ cpu: 1, cpuHistory: [], memUsed: 1, memTotal: 2, disks: null })).toBeNull();
});

test("parseSystem accepts the published shape, with or without a first CPU reading", () => {
  const c = { root: "C:", free: 1, total: 2 };
  const d = { root: "D:", free: 3, total: 4 };
  const base = { cpuHistory: [1, 2], memUsed: 1, memTotal: 2, disks: [c, d] };
  expect(parseSystem({ ...base, cpu: 12 })?.cpu).toBe(12);
  expect(parseSystem({ ...base, cpu: null })?.cpu).toBeNull();
  expect(parseSystem({ ...base, cpu: null })?.disks).toEqual([c, d]);
  expect(parseSystem({ ...base, cpu: null, disks: [] })?.disks).toEqual([]);
});
