import type { WidgetManifest } from "../types";
import { Aircraft } from "./Aircraft";
import { AircraftBar } from "./AircraftBar";
import { parseAircraft, type AircraftView } from "./parse";
import { aircraftSample } from "./sample";

/** The aircraft widget: the aircraft over the house, from the `aircraft` source. */
export const aircraftManifest: WidgetManifest<AircraftView | null> = {
  kind: "aircraft",
  name: "Avions",
  description: "Les avions qui passent au-dessus de la maison, d’où ils viennent et où ils vont ; un radar en grand.",
  sizes: ["small", "wide", "large"],
  glyph: "M21 15.5v-2l-8-5V4a1 1 0 0 0-2 0v4.5l-8 5v2l8-2.5V18l-2 1.5V21l3-1 3 1v-1.5L13 18v-5z",
  source: ({ settings }) => {
    const { followWeather, radiusKm } = settings.aircraft;
    if (!followWeather) return `Maison · ${radiusKm} km`;
    return settings.place ? `${settings.place.name} · ${radiusKm} km` : `${radiusKm} km`;
  },
  settingsPage: "aircraft",
  menu: ({ settings }) => [
    {
      type: "action",
      label: "Régler le lieu et le rayon…",
      hint: `${settings.aircraft.radiusKm} km`,
      run: { intent: "openSettings", page: "aircraft" },
    },
  ],
  select: (snapshot) => parseAircraft(snapshot.widgets.aircraft),
  parse: parseAircraft,
  sample: aircraftSample,
  Component: Aircraft,
  Bar: AircraftBar,
  barHint: "Les avions qui passent au-dessus",
};
