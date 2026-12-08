import type { Plane } from "./parse";

const whole = new Intl.NumberFormat("fr-FR", { maximumFractionDigits: 0 });
const decimal = new Intl.NumberFormat("fr-FR", { minimumFractionDigits: 1, maximumFractionDigits: 1 });

/**
 * An altitude, « 11 300 m ».
 * @param metres - The altitude.
 * @returns It in French notation.
 */
export const formatAltitude = (metres: number) => `${whole.format(metres)} m`;

/**
 * A distance, « 2,4 km ».
 * @param km - The distance.
 * @returns It with one decimal and a French comma.
 */
export const formatDistance = (km: number) => `${decimal.format(km)} km`;

/**
 * A speed, « 880 km/h ».
 * @param kmh - The speed.
 * @returns It in French notation.
 */
export const formatSpeed = (kmh: number) => `${whole.format(kmh)} km/h`;

/**
 * The line under a callsign: « Bruxelles → Londres » when the route is known,
 * else the airline, else nothing.
 * @param plane - The aircraft's route and airline.
 * @returns The text to show, possibly empty.
 */
export function routeLine(plane: Pick<Plane, "origin" | "destination" | "airline">): string {
  if (plane.origin !== null && plane.destination !== null) return `${plane.origin} → ${plane.destination}`;
  return plane.airline ?? "";
}

/**
 * Whole minutes until a retry, rounded up, at least one.
 * @param retryAtMs - When the retry is due, in ms since the epoch.
 * @param now - The current time.
 * @returns The minutes to show.
 */
export function retryMinutes(retryAtMs: number, now: Date): number {
  return Math.max(1, Math.ceil((retryAtMs - now.getTime()) / 60_000));
}

/**
 * Where an aircraft goes on the radar, from its centre: north up, east right,
 * the radius on the edge (an aircraft beyond it stays on the edge).
 * @param bearing - Direction from the house, degrees from north.
 * @param distanceKm - Distance from the house.
 * @param radiusKm - The radius the edge stands for.
 * @param edge - The radius of the radar, in pixels.
 * @returns The offset from the centre, in pixels (y grows downwards).
 */
export function radarPoint(bearing: number, distanceKm: number, radiusKm: number, edge: number): { x: number; y: number } {
  const r = (Math.min(distanceKm, radiusKm) / radiusKm) * edge;
  const a = (bearing * Math.PI) / 180;
  return { x: Math.sin(a) * r, y: -Math.cos(a) * r };
}
