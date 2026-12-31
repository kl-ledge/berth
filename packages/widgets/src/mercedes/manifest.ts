import type { BarMenuEntry, WidgetManifest } from "../types";
import { Mercedes } from "./Mercedes";
import { MercedesBar } from "./MercedesBar";
import { parseMercedes, type MercedesData } from "./parse";
import { HEAT } from "./PreheatButton";
import { mercedesSample } from "./sample";

/**
 * The preheat entry of the bar menu, in its four looks, with the heat icon at its end except while
 * the command is sent; none unless the view is ready and
 * preheating can be used.
 * @param data - The Mercedes view, `null` until the source publishes.
 * @returns The entries.
 */
export function mercedesBarMenu(data: MercedesData | null): BarMenuEntry[] {
  if (!data || data.state !== "ready" || !data.preheatAvailable) return [];
  switch (data.preheat) {
    case "sending":
      return [{ label: "Envoi à la voiture…", action: "preheat", disabled: true }];
    case "on":
      return [{ label: "Arrêter le préchauffage", action: "preheat", payload: { on: false }, glyph: HEAT }];
    case "failed":
      return [{ label: "Réessayer le préchauffage", action: "preheat", payload: { on: true }, glyph: HEAT }];
    default:
      return [{ label: "Préchauffer", action: "preheat", payload: { on: true }, glyph: HEAT }];
  }
}

/** The Mercedes widget: the battery and the charge of the car, from the `mercedes` source. */
export const mercedesManifest: WidgetManifest<MercedesData | null> = {
  kind: "mercedes",
  name: "Mercedes",
  description: "La batterie et la charge de ta voiture électrique Mercedes.",
  sizes: ["small", "wide", "large"],
  glyph: "M5 17h14M5 17v2h2v-2M17 17v2h2v-2M4 17v-4l2-5a2 2 0 0 1 1.9-1.3h8.2A2 2 0 0 1 18 8l2 5v4M4 13h16M8 15h.01M16 15h.01",
  source: () => "Service Mercedes me",
  settingsPage: "mercedes",
  select: (snapshot) => parseMercedes(snapshot.widgets.mercedes),
  parse: parseMercedes,
  sample: mercedesSample,
  Component: Mercedes,
  Bar: MercedesBar,
  barHidden: () => false,
  barHint: "Batterie et charge de la voiture",
  barMenu: mercedesBarMenu,
};
