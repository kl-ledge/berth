import { expect, test } from "vitest";
import { monthWeeks, type DayCell, type WeekRow } from "./weeks";

const ymd = (d: Date) => [d.getFullYear(), d.getMonth() + 1, d.getDate()];

/** The cell at a row and column; fails the test when the grid has none there. */
function cell(rows: WeekRow[], row: number, column: number): DayCell {
  const found = rows[row]?.days[column];
  if (!found) throw new Error(`no cell at ${row}, ${column}`);
  return found;
}

test("December 2026 starts on Monday 30 November and ends on 10 January", () => {
  const rows = monthWeeks(2026, 11);
  expect(rows).toHaveLength(6);
  expect(rows.every((row) => row.days.length === 7)).toBe(true);
  expect(ymd(cell(rows, 0, 0).date)).toEqual([2026, 11, 30]);
  expect(cell(rows, 0, 0).inMonth).toBe(false);
  expect(cell(rows, 0, 1).inMonth).toBe(true);
  expect(ymd(cell(rows, 5, 6).date)).toEqual([2027, 1, 10]);
  expect(rows.map((row) => row.week)).toEqual([49, 50, 51, 52, 53, 1]);
});

test("a month starting on a Monday starts on its 1st and still has six rows", () => {
  const rows = monthWeeks(2027, 1); // February 2027
  expect(rows).toHaveLength(6);
  expect(ymd(cell(rows, 0, 0).date)).toEqual([2027, 2, 1]);
  expect(cell(rows, 0, 0).inMonth).toBe(true);
  expect(ymd(cell(rows, 5, 6).date)).toEqual([2027, 3, 14]);
});

test("the days run one after the other across the daylight-saving change", () => {
  const days = monthWeeks(2027, 2).flatMap((row) => row.days.map((day) => day.date)); // March 2027
  expect(days).toHaveLength(42);
  days.forEach((day, i) => {
    const first = days[0] ?? day;
    expect(ymd(day)).toEqual(ymd(new Date(first.getFullYear(), first.getMonth(), first.getDate() + i)));
  });
});
