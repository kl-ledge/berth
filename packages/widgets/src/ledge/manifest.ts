import type { WidgetManifest } from "../types";
import { Ledge } from "./Ledge";
import { ledgeBarMenu, LedgeBar } from "./LedgeBar";
import { parseLedge, type LedgeData } from "./parse";
import { ledgeSample } from "./sample";

/** The Ledge widget: the agent sessions Ledge knows, from the `ledge` source. */
export const ledgeManifest: WidgetManifest<LedgeData | null> = {
  kind: "ledge",
  name: "Ledge",
  description: "Les sessions d'agents Ledge : qui travaille, qui t'attend.",
  sizes: ["small", "wide", "large"],
  glyph: "M8 6h8a4 4 0 0 1 4 4v4a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4v-4a4 4 0 0 1 4-4zM9 12h.01M15 12h.01",
  source: () => "Daemon Ledge (WSL)",
  select: (snapshot) => parseLedge(snapshot.widgets.ledge),
  parse: parseLedge,
  sample: ledgeSample,
  Component: Ledge,
  Bar: LedgeBar,
  barHint: "Sessions d'agents",
  barHidden: (data) => data?.state === "absent",
  barMenu: ledgeBarMenu,
};
