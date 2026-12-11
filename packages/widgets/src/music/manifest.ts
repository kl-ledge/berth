import type { MediaState } from "../snapshot";
import type { WidgetManifest } from "../types";
import { Music } from "./Music";
import { MusicBar } from "./MusicBar";

/** The music widget: renders the snapshot's media state, `null` when nothing plays. */
export const musicManifest: WidgetManifest<MediaState | null> = {
  kind: "music",
  name: "Musique",
  description: "Pilote le lecteur en cours ; la pochette grandit avec la tuile.",
  sizes: ["small", "wide", "large"],
  select: (snapshot) => snapshot.media,
  Component: Music,
  Bar: MusicBar,
  // Nothing playing: the bar keeps its room for the other widgets.
  barHidden: (media) => media === null,
};
