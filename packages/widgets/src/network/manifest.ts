import type { WidgetManifest } from "../types";
import { Network } from "./Network";
import { NetworkBar } from "./NetworkBar";
import { parseNetwork, type NetworkData } from "./parse";

/** The network widget: fed by the `network` source through `snapshot.widgets`. */
export const networkManifest: WidgetManifest<NetworkData | null> = {
  kind: "network",
  name: "Réseau",
  description: "Débit descendant et montant de la connexion, chaque seconde.",
  sizes: ["small", "wide"],
  select: (snapshot) => parseNetwork(snapshot.widgets.network),
  parse: parseNetwork,
  Component: Network,
  Bar: NetworkBar,
};
