import {
  renderSize,
  SAMPLE_COVER,
  Tile,
  tileDimensions,
  WidgetActionsContext,
  widgetSizeOf,
  type TileSize,
  type WidgetActions,
  type WidgetManifest,
} from "@berth/widgets";
import { useLayoutEffect, useMemo, useRef, useState, type RefObject } from "react";
import { fadeAttributes } from "../../lib/surface";
import { useWornTheme } from "../../lib/theme";
import { useNow } from "../../lib/useNow";
import { WidgetBoundary } from "../widget/WidgetBoundary";

/** Room kept around the tile, both sides together, in logical px. */
const MARGIN = 28;
/** The scale of a tile on a stage with no height left: a zoom of 0 would count as none. */
const SMALLEST = 0.05;

/** What the previewed widget may ask: its sample's cover, and nothing that reaches Rust. */
const ACTIONS: WidgetActions = {
  openWidgetSettings: () => undefined,
  mediaCommand: () => undefined,
  mediaArt: () => Promise.resolve(SAMPLE_COVER.url),
  send: () => Promise.resolve(null),
};

/** The size of `ref`'s element, its own layout one: the card's entrance scales it on screen. `null` until measured. */
function useRoom(ref: RefObject<HTMLElement | null>): { width: number; height: number } | null {
  const [room, setRoom] = useState<{ width: number; height: number } | null>(null);
  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) return;
    const measure = () => setRoom({ width: element.clientWidth, height: element.clientHeight });
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, [ref]);
  return room;
}

/** The real component of one of Berth's widgets, on its sample. */
function Sample({ manifest, size, now }: { manifest: WidgetManifest; size: TileSize; now: Date }) {
  const data = useMemo(() => manifest.sample?.(now), [manifest, now]);
  return <manifest.Component size={renderSize(manifest.sizes, widgetSizeOf(size))} data={data} now={now} />;
}

/** A widget by its icon and name: an installed one, since a page hosts at most one of their views, or one that failed. */
function NameTile({ manifest, size }: { manifest: WidgetManifest; size: TileSize }) {
  return (
    <Tile size={size}>
      <div className="berth-gallery-named">
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path d={manifest.glyph} />
        </svg>
        <span>{manifest.name}</span>
      </div>
    </Tile>
  );
}

/**
 * The gallery's stage: the chosen widget as its tile would look on the desktop, over the
 * wallpaper, with the widgets' transparency and the theme worn. The tile is scaled down to the
 * room left, never up. Nothing in it takes the pointer or the focus, and it asks Rust for nothing.
 * @param props - The `manifest` and `size` to show; `transparency` of the widgets, 0 to 100; the `wallpaper` as an image URL, or `null` for a plain ground; `tile`, set to the box of the tile.
 * @returns The stage.
 */
export function WidgetPreview({
  manifest,
  size,
  transparency,
  wallpaper,
  tile,
}: {
  manifest: WidgetManifest;
  size: TileSize;
  transparency: number;
  wallpaper: string | null;
  tile: RefObject<HTMLDivElement | null>;
}) {
  const stage = useRef<HTMLDivElement>(null);
  const room = useRoom(stage);
  const theme = useWornTheme();
  const now = useNow();
  const { width, height } = tileDimensions(size);
  const zoom = room ? Math.max(SMALLEST, Math.min(1, (room.height - MARGIN) / height, (room.width - MARGIN) / width)) : 1;
  const named = <NameTile manifest={manifest} size={size} />;
  return (
    <div ref={stage} className="berth-gallery-stage berth-fade" data-theme={theme} {...fadeAttributes(transparency)} inert>
      {wallpaper !== null && <img className="berth-gallery-wall" src={wallpaper} alt="" />}
      {/* Keyed by what it shows: a widget that failed at one size is tried again at another. */}
      <div key={`${manifest.kind} ${size}`} ref={tile} className="berth-gallery-tile" style={{ zoom }}>
        <WidgetActionsContext.Provider value={ACTIONS}>
          <WidgetBoundary fallback={named}>{manifest.sample ? <Sample manifest={manifest} size={size} now={now} /> : named}</WidgetBoundary>
        </WidgetActionsContext.Provider>
      </div>
    </div>
  );
}
