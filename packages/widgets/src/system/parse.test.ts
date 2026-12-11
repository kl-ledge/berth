import { expect, test } from "vitest";
import { parseSystem } from "./parse";

test("parseSystem refuses a wrong shape", () => {
  expect(parseSystem({ cpu: "x" })).toBeNull();
  expect(parseSystem(undefined)).toBeNull();
  expect(parseSystem({ cpu: 1, cpuHistory: [], gpu: "x", gpuHistory: [], memUsed: 1, memTotal: 2, disks: [] })).toBeNull();
  expect(parseSystem({ cpu: 1, cpuHistory: [], gpu: 1, gpuHistory: "x", memUsed: 1, memTotal: 2, disks: [] })).toBeNull();
  expect(parseSystem({ cpu: 1, cpuHistory: [], gpu: 1, gpuHistory: [], memUsed: 1, memTotal: 2, disks: [{ root: "C:" }] })).toBeNull();
  expect(parseSystem({ cpu: 1, cpuHistory: [], gpu: 1, gpuHistory: [], memUsed: 1, memTotal: 2, disks: null })).toBeNull();
});

test("parseSystem accepts the published shape, with or without first CPU/GPU readings", () => {
  const c = { root: "C:", free: 1, total: 2 };
  const d = { root: "D:", free: 3, total: 4 };
  const base = { cpuHistory: [1, 2], gpuHistory: [5, 10], memUsed: 1, memTotal: 2, disks: [c, d] };
  expect(parseSystem({ ...base, cpu: 12, gpu: 18 })?.cpu).toBe(12);
  expect(parseSystem({ ...base, cpu: 12, gpu: 18 })?.gpu).toBe(18);
  expect(parseSystem({ ...base, cpu: null, gpu: null })?.cpu).toBeNull();
  expect(parseSystem({ ...base, cpu: null, gpu: null })?.gpu).toBeNull();
  expect(parseSystem({ ...base, cpu: null, gpu: null })?.disks).toEqual([c, d]);
  expect(parseSystem({ ...base, cpu: null, gpu: null, disks: [] })?.disks).toEqual([]);
});
