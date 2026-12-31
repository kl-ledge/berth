import { minutesBefore } from "../sampleTime";
import type { MercedesData } from "./parse";

/** Minutes left to charge from 78 % to 100 % at 11 kW. */
const LEFT_MIN = 80;

/**
 * A made-up car charging at 78 %, for the gallery's preview.
 * @param now - The current time: the charge ends 80 minutes after it.
 * @returns A ready view.
 */
export function mercedesSample(now: Date): MercedesData {
  const end = minutesBefore(now, -LEFT_MIN);
  const two = (n: number) => String(n).padStart(2, "0");
  const readAt = minutesBefore(now, 2).getTime();
  return {
    state: "ready",
    car: "EQA 250+",
    soc: 78,
    charge: "charging",
    powerKw: 11,
    endTime: `${two(end.getHours())}:${two(end.getMinutes())}`,
    endDay: end.getDate() !== now.getDate(),
    rangeKm: 312,
    limit: 100,
    program: "home",
    preheat: "off",
    preheatAvailable: true,
    measuredAt: readAt,
    fetchedAt: readAt,
    unreachable: false,
    updatedAt: readAt,
  };
}
