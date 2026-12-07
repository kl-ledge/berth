/** Unit of a rate. */
export type RateUnit = "Ko/s" | "Mo/s";

const decimal = new Intl.NumberFormat("fr-FR", { minimumFractionDigits: 1, maximumFractionDigits: 1 });

/** Rounds to one decimal the way the display does. */
const round1 = (n: number) => Math.round(n * 10) / 10;

/**
 * The unit a rate is shown in: Ko/s below 1 Mo/s, Mo/s from there; a rate that
 * rounds to 1 000,0 Ko/s counts as 1,0 Mo/s.
 * @param bytesPerSec - The rate.
 * @returns Its unit.
 */
export function unitOf(bytesPerSec: number): RateUnit {
  return round1(bytesPerSec / 1_000) >= 1_000 ? "Mo/s" : "Ko/s";
}

/**
 * A rate as a number and a unit.
 * @param bytesPerSec - The rate (1 Ko = 1 000 o).
 * @param unit - The unit to use; by default the one {@link unitOf} picks.
 * @returns The number with one decimal and a French comma, and the unit.
 */
export function splitRate(bytesPerSec: number, unit: RateUnit = unitOf(bytesPerSec)): { value: string; unit: RateUnit } {
  const divisor = unit === "Mo/s" ? 1_000_000 : 1_000;
  return { value: decimal.format(bytesPerSec / divisor), unit };
}

/**
 * A rate for display, « 12,4 Mo/s ».
 * @param bytesPerSec - The rate.
 * @returns The number and its unit.
 */
export function formatRate(bytesPerSec: number): string {
  const { value, unit } = splitRate(bytesPerSec);
  return `${value} ${unit}`;
}
