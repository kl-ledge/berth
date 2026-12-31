import type { MediaState } from "../snapshot";

/** The cover's picture, drawn for Berth: a low sun over three waves. */
const COVER_SVG =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">' +
  '<rect width="120" height="120" fill="#20384a"/>' +
  '<circle cx="78" cy="46" r="22" fill="#f0b36a"/>' +
  '<path d="M0 62q15-12 30 0t30 0 30 0 30 0v58H0z" fill="#2f6474"/>' +
  '<path d="M-15 80q15-12 30 0t30 0 30 0 30 0 30 0v40H-15z" fill="#4c8c93"/>' +
  '<path d="M0 98q15-12 30 0t30 0 30 0 30 0v22H0z" fill="#8fc1b5"/>' +
  "</svg>";

/** The sample track's cover: the gallery's preview answers `mediaArt` with `url` for this `id`. */
export const SAMPLE_COVER = { id: "sample-cover", url: `data:image/svg+xml,${encodeURIComponent(COVER_SVG)}` } as const;

/**
 * A made-up track playing, for the gallery's preview, with {@link SAMPLE_COVER}.
 * @returns The media state.
 */
export function musicSample(): MediaState {
  return { title: "Marée haute", artist: "Trio Lanterne", playing: true, positionMs: 114_000, durationMs: 300_000, artId: SAMPLE_COVER.id };
}
