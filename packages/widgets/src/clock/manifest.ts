import type { WidgetManifest } from "../types";
import { Clock } from "./Clock";

/** The clock widget: needs nothing from the snapshot. */
export const clockManifest: WidgetManifest<null> = {
  kind: "clock",
  name: "Horloge",
  description: "L’heure à aiguilles ; en large et en grand, l’heure en chiffres et la date.",
  sizes: ["small", "wide", "large"],
  glyph: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2",
  source: () => "Heure de ce PC",
  select: () => null,
  sample: () => null,
  Component: Clock,
};
