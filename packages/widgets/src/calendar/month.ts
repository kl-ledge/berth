/** A month laid out for a Monday-first grid. */
export interface MonthGrid {
  /** Day numbers in reading order; `null` fills the blanks before the 1st. */
  cells: (number | null)[];
  /** Day of the month of the date the grid was built from. */
  today: number;
}

/**
 * Lays out the month of a date in weeks running Monday to Sunday.
 * Works on local dates; never goes through UTC, which shifts days by the offset.
 * @param date - Any moment of the month to lay out.
 * @returns The day cells, blanks before the 1st included, and the day of `date`.
 */
export function monthGrid(date: Date): MonthGrid {
  const year = date.getFullYear();
  const month = date.getMonth();
  const blanks = (new Date(year, month, 1).getDay() + 6) % 7;
  const days = new Date(year, month + 1, 0).getDate();
  const cells: (number | null)[] = [
    ...Array.from<null>({ length: blanks }).fill(null),
    ...Array.from({ length: days }, (_, index) => index + 1),
  ];
  return { cells, today: date.getDate() };
}

/**
 * The ISO 8601 week number: weeks start on Monday, week 1 holds the first Thursday.
 * @param date - A local date.
 * @returns The week number, 1 to 53.
 */
export function isoWeek(date: Date): number {
  const thursday = new Date(date.getFullYear(), date.getMonth(), date.getDate());
  thursday.setDate(thursday.getDate() + 3 - ((thursday.getDay() + 6) % 7));
  const firstThursday = new Date(thursday.getFullYear(), 0, 4);
  firstThursday.setDate(firstThursday.getDate() + 3 - ((firstThursday.getDay() + 6) % 7));
  // Rounding absorbs the 23 h or 25 h days around a daylight-saving change.
  return 1 + Math.round((thursday.getTime() - firstThursday.getTime()) / (7 * 24 * 60 * 60 * 1000));
}
