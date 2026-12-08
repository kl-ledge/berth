import type { WidgetManifest } from "../types";
import { parseSystem, type SystemData } from "./parse";
import { System } from "./System";

/** The system widget: fed by the `system` source through `snapshot.widgets`. */
export const systemManifest: WidgetManifest<SystemData | null> = {
  kind: "system",
  name: "Système",
  description: "Processeur, mémoire et disque système, toutes les 2 s.",
  sizes: ["small", "wide"],
  select: (snapshot) => parseSystem(snapshot.widgets.system),
  parse: parseSystem,
  Component: System,
};
