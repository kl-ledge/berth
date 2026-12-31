import type { MediaState } from "../snapshot";
import type { WidgetManifest } from "../types";
import { Music } from "./Music";
import { MusicBar } from "./MusicBar";
import { musicSample } from "./sample";

/** The music widget: renders the snapshot's media state, `null` when nothing plays. */
export const musicManifest: WidgetManifest<MediaState | null> = {
  kind: "music",
  name: "Musique",
  description: "Pilote le lecteur en cours ; la pochette grandit avec la tuile.",
  sizes: ["small", "wide", "large"],
  glyph: "M9 18V6l10-2v12M9 18a2 2 0 1 1-4 0 2 2 0 0 1 4 0zM19 16a2 2 0 1 1-4 0 2 2 0 0 1 4 0z",
  source: () => "Lecteur en cours",
  menu: ({ media }) => [
    {
      type: "action",
      label: media?.playing ? "Pause" : "Lecture",
      disabled: media === null,
      run: { intent: "mediaCommand", action: "playPause" },
    },
    {
      type: "action",
      label: "Piste suivante",
      disabled: media === null,
      run: { intent: "mediaCommand", action: "next" },
    },
    {
      type: "action",
      label: "Piste précédente",
      disabled: media === null,
      run: { intent: "mediaCommand", action: "previous" },
    },
  ],
  select: (snapshot) => snapshot.media,
  sample: musicSample,
  Component: Music,
  Bar: MusicBar,
  barHint: "Ce qui joue, masqué sinon",
  // Nothing playing: the bar keeps its room for the other widgets.
  barHidden: (media) => media === null,
};
