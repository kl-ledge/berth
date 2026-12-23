import { calendarManifest } from "./calendar/manifest";
import { clockManifest } from "./clock/manifest";
import { musicManifest } from "./music/manifest";
import { networkManifest } from "./network/manifest";
import type { WidgetKind } from "./snapshot";
import { systemManifest } from "./system/manifest";
import type { WidgetManifest } from "./types";
import { weatherManifest } from "./weather/manifest";
import { aircraftManifest } from "./aircraft/manifest";
import { lolManifest } from "./lol/manifest";
import { mercedesManifest } from "./mercedes/manifest";
import { ledgeManifest } from "./ledge/manifest";
import { missionsManifest } from "./ledge-missions/manifest";

/** Forgets a manifest's data type so manifests of different widgets share one list. */
function entry<D>(manifest: WidgetManifest<D>): WidgetManifest {
  return manifest as unknown as WidgetManifest;
}

/** Every widget Berth can place, one line per widget. */
export const registry: readonly WidgetManifest[] = [
  entry(clockManifest),
  entry(weatherManifest),
  entry(musicManifest),
  entry(calendarManifest),
  entry(systemManifest),
  entry(networkManifest),
  entry(aircraftManifest),
  entry(lolManifest),
  entry(mercedesManifest),
  entry(ledgeManifest),
  entry(missionsManifest),
];

/**
 * The widgets that have a view for the top bar, in registry order.
 * @returns Their manifests.
 */
export function barManifests(): WidgetManifest[] {
  return registry.filter((manifest) => manifest.Bar !== undefined);
}

/**
 * Finds the manifest of a widget kind.
 * @param kind - The kind to look up.
 * @returns Its manifest, or `undefined` while no widget of that kind exists.
 */
export function manifestFor(kind: WidgetKind): WidgetManifest | undefined {
  return registry.find((manifest) => manifest.kind === kind);
}
