import { expect, test } from "vitest";
import { tipShift } from "./tip";

test("a pill with room on both sides stays centred on its icon", () => {
  expect(tipShift(300, 120, 600)).toBe(0);
});

test("a pill past the left edge shifts right to stay inside the window", () => {
  // Centre 55, width 170: left edge at -30; it must start at 4.
  expect(tipShift(55, 170, 600)).toBe(34);
});

test("a pill past the right edge shifts left to stay inside the window", () => {
  // Centre 545, width 170: right edge at 630; it must end at 596.
  expect(tipShift(545, 170, 600)).toBe(-34);
});

test("a pill wider than the window starts at its left margin", () => {
  expect(tipShift(100, 700, 600)).toBe(254);
});
