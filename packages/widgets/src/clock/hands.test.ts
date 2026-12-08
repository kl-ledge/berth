import { expect, test } from "vitest";
import { handAngles } from "./hands";

test("hands at 14:32", () => {
  expect(handAngles(new Date(2026, 11, 6, 14, 32))).toEqual({ hour: 76, minute: 192 });
});

test("hands at midnight point straight up", () => {
  expect(handAngles(new Date(2026, 11, 6, 0, 0))).toEqual({ hour: 0, minute: 0 });
});

test("hour hand wraps after noon", () => {
  expect(handAngles(new Date(2026, 11, 6, 12, 30))).toEqual({ hour: 15, minute: 180 });
});
