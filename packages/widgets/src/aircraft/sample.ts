import type { AircraftView } from "./parse";

/**
 * Two made-up aircraft over the house, for the gallery's preview.
 * @returns A ready view, nearest first.
 */
export function aircraftSample(): AircraftView {
  return {
    state: "ready",
    radiusKm: 10,
    total: 2,
    aircraft: [
      {
        callsign: "AFR1180",
        airline: "Air France",
        origin: "Paris",
        destination: "Oslo",
        altitudeM: 10_900,
        speedKmh: 842,
        track: 20,
        distanceKm: 3.4,
        bearing: 40,
      },
      {
        callsign: "SWR352",
        airline: "Swiss",
        origin: "Genève",
        destination: "Londres",
        altitudeM: 11_300,
        speedKmh: 880,
        track: 315,
        distanceKm: 7.2,
        bearing: 230,
      },
    ],
  };
}
