import type { WidgetManifest } from "../types";
import { Lol } from "./Lol";
import { parseLol, type LolView } from "./parse";
import { lolSample } from "./sample";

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
  glyph: "M4 6l4-3 4 3 4-3 4 3v8l-8 7-8-7zM9 11h6",
  source: () => "Client du jeu sur ce PC",
  settingsPage: "lol",
  menu: ({ settings }) => [
    {
      type: "choice",
      label: "File",
      value: settings.lol.queue,
      options: [
        { value: "solo", label: "Solo", run: { intent: "setLolQueue", queue: "solo" } },
        { value: "flex", label: "Flex", run: { intent: "setLolQueue", queue: "flex" } },
      ],
    },
  ],
  select: (snapshot) => ({ view: parseLol(snapshot.widgets.lol), queue: snapshot.settings.lol.queue }),
  sample: lolSample,
  Component: Lol,
};
