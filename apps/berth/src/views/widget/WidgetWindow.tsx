import {
  manifestFor,
  renderSize,
  WidgetActionsContext,
  type Snapshot,
  type WidgetActions,
  type WidgetManifest,
  type WidgetSize,
} from "@berth/widgets";
import { useMemo, type CSSProperties, type MouseEvent } from "react";
import { intents } from "../../lib/ipc";
import { glassRadius, useRootGlass, useRootSurface, windowMargin } from "../../lib/surface";
import { useNow } from "../../lib/useNow";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { useSnapshot } from "../../lib/useSnapshot";
import { UnavailableTile } from "./Unavailable";
import { WidgetBoundary } from "./WidgetBoundary";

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

/** Opens the tile menu at the cursor in place of the webview's own menu. */
function openMenu(id: number) {
  return (event: MouseEvent) => {
    event.preventDefault();
    void intents.openMenu({ kind: "tile", id }).catch((error: unknown) => console.error("open_menu failed", error));
  };
}

/** Runs the manifest's `select` and renders its component, so that both fall under the boundary above. */
function Widget({ manifest, snapshot, size, now }: { manifest: WidgetManifest<unknown>; snapshot: Snapshot; size: WidgetSize; now: Date }) {
  return <manifest.Component size={renderSize(manifest.sizes, size)} data={manifest.select(snapshot)} now={now} />;
}

/**
 * The view of one tile window: finds the tile in the snapshot, scales it by
 * the widget scale and renders its widget from the registry.
 * @param props - `id` of the tile this window shows.
 */
export function WidgetWindow({ id }: { id: number }) {
  const snapshot = useSnapshot();
  const now = useNow();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.glassPct);
  useRootMotion(snapshot?.settings.motion);
  const tile = snapshot?.tiles.find((candidate) => candidate.id === id);
  const kind = tile?.kind;
  const actions = useMemo(() => actionsFor(kind, id), [kind, id]);
  const manifest = tile && manifestFor(tile.kind);
  if (!snapshot || !tile) return null;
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
  const margin = windowMargin(snapshot.settings.surface);
  const place: CSSProperties = { position: "absolute", left: margin.left, top: margin.top };
  return (
    <div style={frame} onMouseDown={onPress(id)} onContextMenu={openMenu(id)}>
      <div style={place}>
        <WidgetActionsContext.Provider value={actions}>
          {manifest ? (
            <WidgetBoundary
              key={tile.kind}
              fallback={<UnavailableTile id={id} kind={tile.kind} size={tile.size} locked={snapshot.settings.locked} />}
            >
              <Widget manifest={manifest} snapshot={snapshot} size={tile.size} now={now} />
            </WidgetBoundary>
          ) : (
            <UnavailableTile id={id} kind={tile.kind} size={tile.size} locked={snapshot.settings.locked} />
          )}
        </WidgetActionsContext.Provider>
      </div>
    </div>
  );
}
