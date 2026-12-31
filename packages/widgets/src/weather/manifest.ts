import type { WeatherView } from "../snapshot";
import type { WidgetManifest } from "../types";
import { Weather } from "./Weather";
import { weatherSample } from "./sample";

/** The weather widget: renders the snapshot's weather state. */
export const weatherManifest: WidgetManifest<WeatherView> = {
  kind: "weather",
  name: "Météo",
  description: "Le temps du moment ; les jours suivants dès la taille large.",
  sizes: ["small", "wide", "large"],
  glyph: "M7 18h10a4 4 0 0 0 0-8 6 6 0 0 0-11.5 1.5A3.3 3.3 0 0 0 7 18z",
  source: ({ settings }) => (settings.place ? `${settings.place.name} · Open-Meteo` : "Open-Meteo"),
  settingsPage: "weather",
  menu: ({ settings }) => [
    {
      type: "action",
      label: "Changer de ville…",
      hint: settings.place?.name,
      run: { intent: "openSettings", page: "weather" },
    },
  ],
  select: (snapshot) => snapshot.weather,
  sample: weatherSample,
  Component: Weather,
};
