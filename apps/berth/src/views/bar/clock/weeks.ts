import { isoWeek } from "@berth/widgets";

/** One day of the clock panel's grid. */
export interface DayCell {
  /** The day, at local midnight. */
  date: Date;
  /** Whether it belongs to the month on display, rather than to a neighbouring one. */
  inMonth: boolean;
}

/** One week of the grid, Monday to Sunday. */
export interface WeekRow {
  /** The ISO 8601 week number of its Monday. */
  week: number;
  /** Its seven days, Monday first. */
  days: DayCell[];
}

/** Rows in the grid: every month fits in six weeks, and a fixed count keeps the panel's height. */
const ROWS = 6;

/**
 * Lays out a month on six weeks running Monday to Sunday, from the Monday on or before
 * its 1st, neighbouring months' days included. Works on local dates; never goes through
 * UTC, which shifts days by the offset.
 * @param year - The full year.
 * @param month - The month, 0 for January.
 * @returns Six rows of seven days.
 */
export function monthWeeks(year: number, month: number): WeekRow[] {
  const before = (new Date(year, month, 1).getDay() + 6) % 7;
  return Array.from({ length: ROWS }, (_, row) => {
    const monday = 1 - before + row * 7;
    const days = Array.from({ length: 7 }, (_, column) => {
      const date = new Date(year, month, monday + column);
      return { date, inMonth: date.getMonth() === month };
    });
    return { week: isoWeek(new Date(year, month, monday)), days };
  });
}
