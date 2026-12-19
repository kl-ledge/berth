import type { MercedesCharge, MercedesData, MercedesProgram } from "./parse";

const MINUTE = 60_000;
/** Past this age, in minutes, a reading is stale. */
const STALE_MIN = 60;

const minutesSince = (measuredAt: number, now: Date) => Math.max(0, Math.floor((now.getTime() - measuredAt) / MINUTE));

/**
 * How old a reading is: « à l'instant » under a minute, « il y a 12 min » under an hour,
 * « il y a 3 h » under a day, then « il y a 2 j ».
 * @param measuredAt - When the car measured, in ms since the Unix epoch.
 * @param now - The current time.
 * @returns The age, in French.
 */
export function ageText(measuredAt: number, now: Date): string {
  const minutes = minutesSince(measuredAt, now);
  if (minutes < 1) return "à l'instant";
  if (minutes < 60) return `il y a ${minutes} min`;
  if (minutes < 24 * 60) return `il y a ${Math.floor(minutes / 60)} h`;
  return `il y a ${Math.floor(minutes / (24 * 60))} j`;
}

/**
 * When the car was last heard of: its last update, as the Mercedes me app shows it, else (a view
 * cached before the update time existed) when it measured the state of charge. The soc keeps the
 * date of its last change, which may be long before.
 * @param d - The Mercedes view.
 * @returns The time in ms since the Unix epoch, or `null`.
 */
export function seenAt(d: Pick<MercedesData, "updatedAt" | "measuredAt">): number | null {
  return d.updatedAt ?? d.measuredAt;
}

/**
 * Whether a reading is older than an hour.
 * @param measuredAt - When the car measured, in ms since the Unix epoch.
 * @param now - The current time.
 * @returns `true` past 60 minutes.
 */
export function isStale(measuredAt: number, now: Date): boolean {
  return now.getTime() - measuredAt > STALE_MIN * MINUTE;
}

/**
 * A charging power with one decimal: « 10,4 kW ».
 * @param power - The power, in kW.
 * @returns The power, in French.
 */
export function kw(power: number): string {
  return `${power.toFixed(1).replace(".", ",")} kW`;
}

/**
 * When the battery will be full: « Pleine à 10:49 », « Pleine demain à 10:49 ».
 * @param d - The view's end of charge and whether it is on another day.
 * @returns The line, empty without an end time.
 */
export function endLine(d: Pick<MercedesData, "endTime" | "endDay">): string {
  if (d.endTime === null) return "";
  return d.endDay ? `Pleine demain à ${d.endTime}` : `Pleine à ${d.endTime}`;
}

const CHARGE_LABELS: Record<MercedesCharge, string | null> = {
  charging: "En charge",
  done: "Charge terminée",
  paused: "Charge en pause",
  plugged: "Branchée",
  error: "Erreur de charge",
  unplugged: null,
};

/**
 * The tile's state label for a charge; unplugged is the normal state and has none.
 * @param charge - The view's charge.
 * @returns The label, or `null` when unplugged or unknown.
 */
export function chargeLabel(charge: MercedesCharge | null): string | null {
  return charge === null ? null : CHARGE_LABELS[charge];
}

const PROGRAM_LABELS: Record<MercedesProgram, string> = {
  standard: "Standard",
  instant: "Immédiat",
  home: "Domicile",
  work: "Travail",
};

/**
 * The name of a charge program.
 * @param program - The view's program.
 * @returns Its French name, « — » when unknown.
 */
export function programLabel(program: MercedesProgram | null): string {
  return program === null ? "—" : PROGRAM_LABELS[program];
}
