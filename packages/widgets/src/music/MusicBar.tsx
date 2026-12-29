import type { CSSProperties } from "react";
import { BarItem, BarText } from "../BarItem";
import type { MediaState } from "../snapshot";
import type { BarWidgetProps } from "../types";
import { isNetflix } from "./isNetflix";
import { NetflixIcon } from "./NetflixIcon";
import { useArt } from "./useArt";

/** How wide « Titre · Artiste » may grow before it is cut, in pixels: room for most
 * titles with their artist on a landscape screen; a shorter bar cuts it earlier anyway. */
const TEXT_MAX = 400;

/** The cover's side in the bar, and the bar's small radius, in pixels. */
const SIDE = 18;
const RADIUS = 4;
const COVER: CSSProperties = { flex: "none", display: "block", width: SIDE, height: SIDE, borderRadius: RADIUS };

/**
 * The music widget in the top bar: the cover, then « Titre · Artiste » cut at 400 px. It
 * only shows what plays: no transport button (the tile has them), and nothing at all
 * without a media session, which the manifest's `barHidden` keeps out of the bar.
 * @param props - The snapshot's media state, `null` when nothing plays.
 * @returns The bar item, or nothing.
 */
export function MusicBar({ data }: BarWidgetProps<MediaState | null>) {
  const url = useArt(data?.artId ?? null);
  if (!data) return null;
  const line = data.artist ? `${data.title} · ${data.artist}` : data.title;
  return (
    <BarItem label="Musique" title={line}>
      {url ? (
        <img src={url} alt="" draggable={false} style={{ ...COVER, objectFit: "cover" }} />
      ) : isNetflix(data) ? (
        <NetflixIcon size={SIDE} radius={RADIUS} />
      ) : (
        <span
          aria-hidden="true"
          data-testid="bar-art-placeholder"
          style={{ ...COVER, background: "var(--at-raise)", boxShadow: "inset 0 0 0 1px var(--at-line2)" }}
        />
      )}
      <BarText text={line} maxWidth={TEXT_MAX} />
    </BarItem>
  );
}
