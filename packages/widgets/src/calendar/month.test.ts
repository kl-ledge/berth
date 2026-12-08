import { expect, test } from "vitest";
import { isoWeek, monthGrid } from "./month";

test("December 2026 starts on a Tuesday", () => {
  const g = monthGrid(new Date(2026, 11, 6));
  expect(g.cells.slice(0, 3)).toEqual([null, 1, 2]);
  expect(g.cells).toHaveLength(32);
  expect(g.today).toBe(6);
});

test("a month starting on Monday has no leading blanks", () => {
  expect(monthGrid(new Date(2026, 5, 15)).cells[0]).toBe(1);
});

test("a month starting on Sunday has six leading blanks", () => {
  const { cells } = monthGrid(new Date(2026, 10, 3));
  expect(cells.slice(0, 7)).toEqual([null, null, null, null, null, null, 1]);
});

test("February of a leap year has 29 days", () => {
  const { cells } = monthGrid(new Date(2028, 1, 10));
  expect(cells.filter((c) => c !== null)).toHaveLength(29);
});

test("the grid follows the local date, not the UTC one", () => {
  const { cells, today } = monthGrid(new Date(2026, 11, 1, 0, 30));
  expect(today).toBe(1);
  expect(cells.slice(0, 2)).toEqual([null, 1]);
});

test("ISO week of 6 December 2026 is 49", () => {
  expect(isoWeek(new Date(2026, 11, 6))).toBe(49);
});

test("ISO week of 1 January 2027 is 53", () => {
  expect(isoWeek(new Date(2027, 0, 1))).toBe(53);
});
