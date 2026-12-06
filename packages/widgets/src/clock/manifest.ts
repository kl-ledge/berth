import type { WidgetManifest } from "../types";
import { Clock } from "./Clock";

/** The clock widget: needs nothing from the snapshot. */
export const clockManifest: WidgetManifest<null> = {
  kind: "clock",
  name: "Horloge",
  description: "L’heure à aiguilles ; en large et en grand, l’heure en chiffres et la date.",
  sizes: ["small", "wide", "large"],
  select: () => null,
  Component: Clock,
};
