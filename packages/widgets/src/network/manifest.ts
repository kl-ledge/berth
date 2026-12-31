import type { WidgetManifest } from "../types";
import { Network } from "./Network";
import { NetworkBar } from "./NetworkBar";
import { parseNetwork, type NetworkData } from "./parse";
import { networkSample } from "./sample";

/** The network widget: fed by the `network` source through `snapshot.widgets`. */
export const networkManifest: WidgetManifest<NetworkData | null> = {
  kind: "network",
  name: "Réseau",
  description: "Débit descendant et montant de la connexion, chaque seconde.",
  sizes: ["small", "wide"],
  glyph: "M7 4v14M4 15l3 3 3-3M17 20V6M14 9l3-3 3 3",
  source: () => "Connexion active",
  select: (snapshot) => parseNetwork(snapshot.widgets.network),
  parse: parseNetwork,
  sample: networkSample,
  Component: Network,
  Bar: NetworkBar,
  barHint: "Débit montant et descendant",
};
