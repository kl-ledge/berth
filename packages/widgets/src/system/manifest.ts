import type { WidgetManifest } from "../types";
import { parseSystem, type SystemData } from "./parse";
import { System } from "./System";
import { SystemBar } from "./SystemBar";
import { systemSample } from "./sample";

/** The system widget: fed by the `system` source through `snapshot.widgets`. */
export const systemManifest: WidgetManifest<SystemData | null> = {
  kind: "system",
  name: "Système",
  description: "Processeur, GPU, mémoire et disques, toutes les 2 s.",
  sizes: ["small", "wide"],
  glyph: "M6 6h12v12H6zM9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4",
  source: () => "Ce PC, toutes les 2 s",
  select: (snapshot) => parseSystem(snapshot.widgets.system),
  parse: parseSystem,
  sample: systemSample,
  Component: System,
  Bar: SystemBar,
  barHint: "Processeur et mémoire",
};
