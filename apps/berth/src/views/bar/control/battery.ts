import type { BatteryView } from "../../../lib/snapshot";

/** Below this charge, on battery, the note warns. */
const LOW_PERCENT = 20;

/** The battery footer's state line, and whether it warns of a low charge (drawn in coral). */
export interface BatteryNote {
  text: string;
  low: boolean;
}

/**
 * « environ 3 h 10 », « environ 2 h », « environ 45 min », or « moins de 5 min » when
 * Windows' estimate rounds to 0.
 * @param minutes - The time left, a multiple of 5.
 * @returns The French duration.
 */
function timeLeft(minutes: number): string {
  if (minutes < 5) return "moins de 5 min";
  if (minutes < 60) return `environ ${minutes} min`;
  const rest = minutes % 60;
  return `environ ${Math.floor(minutes / 60)} h${rest ? ` ${String(rest).padStart(2, "0")}` : ""}`;
}

/**
 * The state line of the control center's battery footer and of the status bubble: « En charge » while Windows charges,
 * « Branchée, chargée » or « Branchée » plugged in without charging, otherwise
 * « Sur batterie » (« Batterie faible » under 20 %) with the time left when it is known.
 * @param battery - The battery from the snapshot.
 * @returns The French line and whether it warns.
 */
export function batteryNote(battery: BatteryView): BatteryNote {
  if (battery.filling) return { text: "En charge", low: false };
  if (battery.charging) return { text: battery.percent >= 100 ? "Branchée, chargée" : "Branchée", low: false };
  const low = battery.percent < LOW_PERCENT;
  const head = low ? "Batterie faible" : "Sur batterie";
  return { text: battery.minutesLeft === null ? head : `${head} · ${timeLeft(battery.minutesLeft)}`, low };
}
