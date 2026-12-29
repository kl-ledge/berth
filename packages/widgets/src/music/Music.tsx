import type { CSSProperties } from "react";
import type { MediaState, WidgetSize } from "../snapshot";
import { Tile } from "../Tile";
import type { WidgetProps } from "../types";
import { PlayButton, Transport } from "./controls";
import { isNetflix } from "./isNetflix";
import { NetflixIcon } from "./NetflixIcon";
import { Progress } from "./Progress";
import { useArt } from "./useArt";

const EMPTY = "Aucune lecture en cours";

const ink2: CSSProperties = { color: "var(--at-ink2)" };
const column: CSSProperties = { display: "flex", flexDirection: "column", justifyContent: "space-between" };
/** Cover side and corner radius by tile size. */
const ART: Record<WidgetSize, [number, number]> = { small: [64, 10], wide: [120, 12], large: [176, 14] };

/** The cover; without one, Netflix's icon when it plays, else a relief square with a hairline. */
function Art({ size, url, netflix }: { size: WidgetSize; url: string | null; netflix: boolean }) {
  const [side, radius] = ART[size];
  const box: CSSProperties = { flex: "none", display: "block", width: side, height: side, borderRadius: radius };
  if (url) return <img src={url} alt="" draggable={false} style={{ ...box, objectFit: "cover" }} />;
  if (netflix) return <NetflixIcon size={side} radius={radius} />;
  return (
    <span
      aria-hidden="true"
      data-testid="art-placeholder"
      style={{ ...box, background: "var(--at-raise)", boxShadow: "inset 0 0 0 1px var(--at-line2)" }}
    />
  );
}

/** One line cut with an ellipsis; its full text stays in the tooltip. */
function Line({ text, style }: { text: string; style?: CSSProperties }) {
  return (
    <div className="berth-ellipsis" title={text} style={style}>
      {text}
    </div>
  );
}

/** Title and artist, or the empty message. */
function Names({ media, size, center }: { media: MediaState | null; size: WidgetSize; center?: boolean }) {
  const align: CSSProperties = { minWidth: 0, textAlign: center ? "center" : undefined };
  if (!media) {
    // The message wraps instead of being cut, balanced: it is all the tile says.
    const message: CSSProperties = size === "small" ? { ...ink2, fontSize: 12, lineHeight: "16px" } : ink2;
    return <div style={{ ...align, ...message, textWrap: "balance" }}>{EMPTY}</div>;
  }
  const artist: CSSProperties = size === "small" ? { ...ink2, fontSize: 12 } : ink2;
  return (
    <div style={align}>
      <Line text={media.title} style={{ fontWeight: 600 }} />
      {media.artist && <Line text={media.artist} style={artist} />}
    </div>
  );
}

/**
 * The music widget: what the system media session plays, with its cover.
 * Small: cover and play/pause; wide: cover beside the names, progress and
 * the three transport buttons; large: the same stacked under a big cover.
 * Without a session it says « Aucune lecture en cours » and its buttons are
 * disabled.
 * @param props - Tile size and the media state, `null` when nothing plays.
 */
export function Music({ size, data }: WidgetProps<MediaState | null>) {
  const playing = data?.playing ?? false;
  const enabled = data !== null;
  const art = <Art size={size} url={useArt(data?.artId ?? null)} netflix={isNetflix(data)} />;
  if (size === "small") {
    return (
      <Tile size={size}>
        <div className="berth-fill" style={column}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start" }}>
            {art}
            <PlayButton playing={playing} enabled={enabled} px={34} icon={16} />
          </div>
          <Names media={data} size={size} />
        </div>
      </Tile>
    );
  }
  if (size === "wide") {
    return (
      <Tile size={size}>
        <div className="berth-fill" style={{ display: "flex", gap: 14 }}>
          {art}
          <div style={{ ...column, minWidth: 0, flexGrow: 1 }}>
            <Names media={data} size={size} />
            <Progress media={data} />
            <Transport playing={playing} enabled={enabled} px={30} icon={15} />
          </div>
        </div>
      </Tile>
    );
  }
  return (
    <Tile size={size} padding="16px">
      <div className="berth-fill" style={column}>
        <div style={{ display: "flex", justifyContent: "center" }}>{art}</div>
        <Names media={data} size={size} center />
        <Progress media={data} />
        <div style={{ display: "flex", justifyContent: "center" }}>
          <Transport playing={playing} enabled={enabled} px={34} icon={16} />
        </div>
      </div>
    </Tile>
  );
}
