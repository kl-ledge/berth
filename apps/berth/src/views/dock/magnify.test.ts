import { expect, test } from "vitest";
import { magnifiedSize } from "./magnify";

test("magnifiedSize is the base size without a pointer or with magnify off", () => {
  expect(magnifiedSize(2, null, 32, true)).toBe(32);
  expect(magnifiedSize(2, 2.5, 32, false)).toBe(32);
  expect(magnifiedSize(0, null, 27.2, true)).toBe(27.2);
});

test("the item under the pointer reaches 52 px at 100 %", () => {
  expect(magnifiedSize(2, 2.5, 32, true)).toBe(52);
  expect(magnifiedSize(2, 2.5, 48, true)).toBe(78);
});

test("neighbours fall off over 2.6 ranks", () => {
  expect(magnifiedSize(5, 2.5, 32, true)).toBe(32);
  expect(magnifiedSize(3, 2.5, 32, true)).toBe(48);
  expect(magnifiedSize(4, 2.5, 32, true)).toBe(39);
  // Out of reach, a fractional base stays as it is, so far icons do not jump by a rounding.
  expect(magnifiedSize(9, 2.5, 27.2, true)).toBe(27.2);
});
