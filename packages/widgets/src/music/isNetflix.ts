import type { MediaState } from "../snapshot";

/**
 * Whether `media` is Netflix playing without a cover. A browser tells Windows nothing but
 * the page's title, « Netflix »: no artist, no album, no cover, and the browser as source.
 * @param media - The media state, `null` when nothing plays.
 * @returns `true` when Netflix's icon stands in for the cover.
 */
export function isNetflix(media: MediaState | null): boolean {
  return media !== null && media.title === "Netflix" && media.artist === "" && media.artId === null;
}
