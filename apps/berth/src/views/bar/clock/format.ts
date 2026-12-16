const LONG = new Intl.DateTimeFormat("fr-FR", { weekday: "long", day: "numeric", month: "long", year: "numeric" });
const MONTH = new Intl.DateTimeFormat("fr-FR", { month: "long", year: "numeric" });

const capitalize = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/**
 * The clock panel's date in full, with a capital.
 * @param now - The moment to show.
 * @returns For example « Lundi 14 décembre 2026 ».
 */
export function formatLongDate(now: Date): string {
  return capitalize(LONG.format(now));
}

/**
 * The title of the month on display in the clock panel, with a capital.
 * @param year - The full year.
 * @param month - The month, 0 for January.
 * @returns For example « Décembre 2026 ».
 */
export function formatMonthTitle(year: number, month: number): string {
  return capitalize(MONTH.format(new Date(year, month, 1)));
}
