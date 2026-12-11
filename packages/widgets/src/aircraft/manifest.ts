import type { WidgetManifest } from "../types";
import { Aircraft } from "./Aircraft";
import { AircraftBar } from "./AircraftBar";
import { parseAircraft, type AircraftView } from "./parse";

/** The aircraft widget: the aircraft over the house, from the `aircraft` source. */
export const aircraftManifest: WidgetManifest<AircraftView | null> = {
  kind: "aircraft",
  name: "Avions",
  description: "Les avions qui passent au-dessus de la maison, d’où ils viennent et où ils vont ; un radar en grand.",
  sizes: ["small", "wide", "large"],
  select: (snapshot) => parseAircraft(snapshot.widgets.aircraft),
  parse: parseAircraft,
  Component: Aircraft,
  Bar: AircraftBar,
};
