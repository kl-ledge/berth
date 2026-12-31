import type { MediaState } from "../snapshot";

/**
 * A made-up track playing, for the gallery's preview. It has no cover: asking for one is an action.
 * @returns The media state.
 */
export function musicSample(): MediaState {
  return { title: "Marée haute", artist: "Trio Lanterne", playing: true, positionMs: 114_000, durationMs: 300_000, artId: null };
}
