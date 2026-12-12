import type { WidgetManifest } from "../types";
import { Lol } from "./Lol";
import { parseLol, type LolView } from "./parse";

/** What the League tile reads: the published view and the queue chosen in the settings. */
export interface LolData {
  /** The view, `null` before the source has published a valid one. */
  view: LolView | null;
  /** The ranked queue to show. */
  queue: "solo" | "flex";
}

/** The League of Legends widget: rank and latest games from the local client. */
export const lolManifest: WidgetManifest<LolData> = {
  kind: "lol",
  name: "League of Legends",
  description: "Le rang et les dernières parties ; le détail des parties en grand.",
  sizes: ["small", "wide", "large"],
  select: (snapshot) => ({ view: parseLol(snapshot.widgets.lol), queue: snapshot.settings.lol.queue }),
  Component: Lol,
};
