import type { WeatherView } from "../snapshot";
import type { WidgetManifest } from "../types";
import { Weather } from "./Weather";

/** The weather widget: renders the snapshot's weather state. */
export const weatherManifest: WidgetManifest<WeatherView> = {
  kind: "weather",
  name: "Météo",
  description: "Le temps du moment ; les jours suivants dès la taille large.",
  sizes: ["small", "wide", "large"],
  select: (snapshot) => snapshot.weather,
  Component: Weather,
};
