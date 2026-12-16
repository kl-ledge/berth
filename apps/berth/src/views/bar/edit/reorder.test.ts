import { describe, expect, test } from "vitest";
import { clampLeft, dropIndex, previewOrder, reordered, sameOrder, shifts, slots, withLeaving } from "./reorder";

const W = { music: 210, system: 150 };

describe("reorder arithmetic", () => {
  test("slots lay the chips side by side", () => {
    expect(slots(["music", "system"], W, 0, 8)).toEqual([
      { kind: "music", left: 0, width: 210 },
      { kind: "system", left: 218, width: 150 },
    ]);
  });

  test("slots skip a kind without a width", () => {
    expect(slots(["music", "clock", "system"], W, 0, 8).map((s) => s.kind)).toEqual(["music", "system"]);
  });

  test("a chip dragged short of its neighbour's centre keeps its place", () => {
    expect(previewOrder(["music", "system"], W, 0, 8, "music", 100)).toEqual(["music", "system"]);
  });

  test("past the neighbour's centre it takes its place", () => {
    expect(previewOrder(["music", "system"], W, 0, 8, "music", 200)).toEqual(["system", "music"]);
  });

  test("and back past the centre it returns", () => {
    expect(previewOrder(["system", "music"], W, 0, 8, "music", -40)).toEqual(["music", "system"]);
  });

  test("dropIndex is strict at a centre", () => {
    const others = [{ kind: "a", left: 0, width: 100 }];
    expect(dropIndex(others, 50)).toBe(1);
    expect(dropIndex(others, 49.9)).toBe(0);
    expect(dropIndex([], 10)).toBe(0);
  });

  test("reordered moves to an index among the others", () => {
    const order = ["music", "system", "network"];
    expect(reordered(order, "network", 0)).toEqual(["network", "music", "system"]);
    expect(reordered(order, "music", 2)).toEqual(["system", "network", "music"]);
    const same = reordered(order, "clock", 0);
    expect(same).toEqual(order);
    expect(same).not.toBe(order);
  });

  test("clampLeft keeps the chip inside the zone", () => {
    const zone = { left: 0, right: 300 };
    expect(clampLeft(-20, 100, zone)).toBe(0);
    expect(clampLeft(250, 100, zone)).toBe(200);
    expect(clampLeft(50, 100, zone)).toBe(50);
  });

  test("shifts reports only moved chips", () => {
    expect(shifts({ a: 0, b: 218 }, { a: 158, b: 0 })).toEqual({ a: -158, b: 218 });
    expect(shifts({ a: 0, b: 218 }, { a: 0, b: 218 })).toEqual({});
  });

  test("withLeaving puts a removed chip back where it was, once", () => {
    expect(withLeaving(["system"], [{ kind: "music", index: 0 }])).toEqual(["music", "system"]);
    expect(withLeaving(["music", "system"], [{ kind: "music", index: 0 }])).toEqual(["music", "system"]);
    expect(withLeaving(["system"], [{ kind: "music", index: 9 }])).toEqual(["system", "music"]);
  });

  test("sameOrder is true for equal lists, false for another order or length", () => {
    expect(sameOrder(["a", "b"], ["a", "b"])).toBe(true);
    expect(sameOrder(["a", "b"], ["b", "a"])).toBe(false);
    expect(sameOrder(["a"], ["a", "b"])).toBe(false);
  });
});
