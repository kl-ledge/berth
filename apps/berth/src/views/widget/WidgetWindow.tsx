import { renderSize, WidgetActionsContext, type Snapshot, type WidgetActions, type WidgetManifest, type WidgetSize } from "@berth/widgets";
import { useEffect, useMemo, useRef, useState, type CSSProperties, type MouseEvent } from "react";
import { intents } from "../../lib/ipc";
import { listenHere } from "../../lib/listenHere";
import { externalIn, manifestIn } from "../../lib/manifests";
import { glassRadius, partSurface, useRootBare, useRootGlass, useRootSurface, windowMargin } from "../../lib/surface";
import { useNow } from "../../lib/useNow";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { useSnapshot } from "../../lib/useSnapshot";
import { BrokenTile, ExternalFrame } from "./ExternalFrame";
import { UnavailableTile } from "./Unavailable";
import { WidgetBoundary } from "./WidgetBoundary";
import "./widget.css";

/** Event Rust sends a tile whose flight landed: it lights the accent halo. */
export const TILE_LANDED_EVENT = "berth://tile-landed";
/** Event Rust sends a removed tile: it plays its exit before Rust destroys the window. */
export const TILE_LEAVING_EVENT = "berth://tile-leaving";

/** How a new tile is born: it fades in (reduced motion) or flies in from where it was asked for (full motion). */
export type Born = "fade" | "flight";

/**
 * Reads how the tile is born from its window's URL (`born=fade` or `born=flight`).
 * @param params - The window's URL parameters.
 * @returns The birth, or `null` for a tile that simply appears.
 */
export function bornFromParams(params: URLSearchParams): Born | null {
  const born = params.get("born");
  return born === "fade" || born === "flight" ? born : null;
}

/**
 * The value as last found: a removed tile is gone from the next snapshot while its window
 * still plays its exit, so its card stays drawn until Rust destroys the window.
 */
function useKept<T>(value: T | undefined): T | undefined {
  const [kept, setKept] = useState(value);
  if (value !== undefined && value !== kept) setKept(value);
  return value ?? kept;
}

/**
 * The tile's birth and exit, as attributes of its frame: `data-born="fade"` from the first
 * paint, `data-born="halo"` once its flight landed, `data-leaving` once it is removed. A flying
 * tile tells Rust it is drawn once both listeners are in place and its card is on screen, so
 * that the landing cannot come before the view listens.
 */
function useBirth(id: number, born: Born | null | undefined, present: boolean) {
  const [landed, setLanded] = useState(false);
  const [leaving, setLeaving] = useState(false);
  const [listening, setListening] = useState(false);
  const told = useRef(false);
  useEffect(() => {
    let live = true;
    const stops = [listenHere(TILE_LANDED_EVENT, () => setLanded(true)), listenHere(TILE_LEAVING_EVENT, () => setLeaving(true))];
    void Promise.all(stops).then(() => {
      if (live) setListening(true);
    });
    return () => {
      live = false;
      for (const stop of stops) void stop.then((unlisten) => unlisten());
    };
  }, []);
  useEffect(() => {
    if (born !== "flight" || !listening || !present || told.current) return;
    told.current = true;
    void intents.tileDrawn(id).catch((error: unknown) => console.error("tile_drawn failed", error));
  }, [id, born, listening, present]);
  return {
    "data-born": landed ? "halo" : born === "fade" ? "fade" : undefined,
    "data-leaving": leaving ? "" : undefined,
  };
}

/** What widgets may ask of the app; each call is fire-and-forget, except `send`, which rejects with the failure after it is logged. */
function actionsFor(kind: string | undefined, id: number): WidgetActions {
  return {
    openWidgetSettings: () => {
      void intents.openSettings("widgets").catch((error: unknown) => console.error("open_settings failed", error));
    },
    mediaCommand: (action) => {
      void intents.mediaCommand(action).catch((error: unknown) => console.error("media_command failed", error));
    },
    mediaArt: (artId) => intents.mediaArt(artId),
    send: (name, payload) =>
      intents.widgetAction(kind ?? "", id, name, payload ?? null).catch((error: unknown) => {
        console.error("widget_action failed", error);
        throw error;
      }),
  };
}

/**
 * On a press: closes the tile menu, and starts a drag on a left press anywhere but on a
 * button. The press makes this tile the foreground window, which the menu takes for one
 * of Berth's and so stays open; Rust then sends the tile back down and gives the
 * foreground back (`front.rs`).
 */
function onPress(id: number) {
  return (event: MouseEvent) => {
    if (event.button === 2) return;
    void intents.closeMenu().catch((error: unknown) => console.error("close_menu failed", error));
    if (event.button !== 0 || (event.target as Element).closest("button")) return;
    // A refusal (layout locked) leaves the tile where it is; nothing to show.
    void intents.grab(id).catch(() => undefined);
  };
}

/** Reports the pointer entering (`over`) or leaving tile `id`, for its size pill. */
function hover(id: number, over: boolean) {
  return () => {
    void intents.sizePillHover(id, over).catch((error: unknown) => console.error("size_pill_hover failed", error));
  };
}

/** Opens the tile menu at the cursor in place of the webview's own menu. */
function openMenu(id: number) {
  return (event: MouseEvent) => {
    event.preventDefault();
    void intents.openMenu({ kind: "tile", id }).catch((error: unknown) => console.error("open_menu failed", error));
  };
}

/** What {@link Widget} draws. */
interface WidgetInTile {
  id: number;
  manifest: WidgetManifest<unknown>;
  snapshot: Snapshot;
  size: WidgetSize;
  now: Date;
}

/**
 * Hosts an external view in its frame; else runs the manifest's `select` and renders its
 * component, so that both fall under the boundary above.
 */
function Widget({ id, manifest, snapshot, size, now }: WidgetInTile) {
  const external = externalIn(snapshot, manifest.kind);
  if (external) return <ExternalFrame id={id} widget={external} size={renderSize(manifest.sizes, size)} now={now} />;
  return <manifest.Component size={renderSize(manifest.sizes, size)} data={manifest.select(snapshot)} now={now} />;
}

/**
 * The view of one tile window: finds the tile in the snapshot, scales it by
 * the widget scale and renders its widget, one of Berth's or an installed one.
 * @param props - `id` of the tile this window shows; `born`, how it enters ({@link bornFromParams}).
 */
export function WidgetWindow({ id, born }: { id: number; born?: Born | null | undefined }) {
  const snapshot = useSnapshot();
  const now = useNow();
  const surface = partSurface(snapshot?.settings, "widgets");
  const bare = snapshot?.settings.bare.widgets;
  useRootBare(bare);
  useRootSurface(surface);
  useRootTheme(bare ? "dark" : snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.glassPct);
  useRootMotion(snapshot?.settings.motion);
  const tile = useKept(snapshot?.tiles.find((candidate) => candidate.id === id));
  const kind = tile?.kind;
  const actions = useMemo(() => actionsFor(kind, id), [kind, id]);
  const birth = useBirth(id, born, tile !== undefined);
  if (!snapshot || !surface || !tile) return null;
  const manifest = manifestIn(snapshot, tile.kind);
  const broken = manifest ? undefined : externalIn(snapshot, tile.kind);
  // Zoom scales the margins with the tile, as the window itself is sized; the glass
  // radius undoes it, since DWM's corner does not follow the widget scale.
  const pct = snapshot.settings.widgetPct;
  const frame = {
    position: "fixed",
    left: 0,
    top: 0,
    zoom: pct / 100,
    "--glass-radius": glassRadius(pct),
  } as CSSProperties;
  const margin = windowMargin(surface);
  const place: CSSProperties = { position: "absolute", left: margin.left, top: margin.top };
  return (
    <div
      style={frame}
      {...birth}
      onMouseDown={onPress(id)}
      onContextMenu={openMenu(id)}
      onPointerEnter={hover(id, true)}
      onPointerLeave={hover(id, false)}
    >
      <div className="berth-tile-place" style={place}>
        <WidgetActionsContext.Provider value={actions}>
          {manifest ? (
            <WidgetBoundary
              key={tile.kind}
              fallback={<UnavailableTile id={id} kind={tile.kind} size={tile.size} locked={snapshot.settings.locked} />}
            >
              <Widget id={id} manifest={manifest} snapshot={snapshot} size={tile.size} now={now} />
            </WidgetBoundary>
          ) : broken ? (
            <BrokenTile widget={broken} size={tile.size} />
          ) : (
            <UnavailableTile id={id} kind={tile.kind} size={tile.size} locked={snapshot.settings.locked} />
          )}
        </WidgetActionsContext.Provider>
      </div>
    </div>
  );
}
