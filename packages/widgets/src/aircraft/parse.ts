import { isRecord } from "../guardBasics";

/** One aircraft (mirror of the Rust `berth_core::aircraft::Plane`). */
export interface Plane {
  /** Flight callsign, else registration, else the ICAO 24-bit address. */
  callsign: string;
  /** Airline name, when known. */
  airline: string | null;
  /** Departure city, when the route is known. */
  origin: string | null;
  /** Arrival city, when the route is known. */
  destination: string | null;
  /** Altitude in metres. */
  altitudeM: number;
  /** Ground speed in km/h. */
  speedKmh: number | null;
  /** Course over the ground, degrees from north. */
  track: number | null;
  /** Distance from the house, in km. */
  distanceKm: number;
  /** Direction from the house, degrees from north. */
  bearing: number;
}

/** What the aircraft source publishes (mirror of the Rust `AircraftView`). */
export type AircraftView =
  | { state: "unset" }
  | { state: "loading" }
  | { state: "ready"; radiusKm: number; aircraft: Plane[]; total: number }
  | { state: "unavailable"; retryAtMs: number };

const isNumber = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const isText = (v: unknown): v is string | null => v === null || typeof v === "string";
const isNumberOrNull = (v: unknown): v is number | null => v === null || isNumber(v);

function parsePlane(raw: unknown): Plane | null {
  if (!isRecord(raw)) return null;
  const { callsign, airline, origin, destination, altitudeM, speedKmh, track, distanceKm, bearing } = raw;
  if (typeof callsign !== "string" || !isText(airline) || !isText(origin) || !isText(destination)) return null;
  if (!isNumber(altitudeM) || !isNumberOrNull(speedKmh) || !isNumberOrNull(track)) return null;
  if (!isNumber(distanceKm) || !isNumber(bearing)) return null;
  return { callsign, airline, origin, destination, altitudeM, speedKmh, track, distanceKm, bearing };
}

/**
 * Checks the raw entry of the aircraft widget.
 * @param raw - The value of `snapshot.widgets.aircraft`.
 * @returns The view, or `null` when it does not have a published shape.
 */
export function parseAircraft(raw: unknown): AircraftView | null {
  if (!isRecord(raw)) return null;
  switch (raw.state) {
    case "unset":
    case "loading":
      return { state: raw.state };
    case "unavailable":
      return isNumber(raw.retryAtMs) ? { state: "unavailable", retryAtMs: raw.retryAtMs } : null;
    case "ready": {
      const { radiusKm, aircraft, total } = raw;
      if (!isNumber(radiusKm) || !isNumber(total) || !Array.isArray(aircraft)) return null;
      const planes = aircraft.map(parsePlane);
      if (planes.some((p) => p === null)) return null;
      return { state: "ready", radiusKm, aircraft: planes as Plane[], total };
    }
    default:
      return null;
  }
}
