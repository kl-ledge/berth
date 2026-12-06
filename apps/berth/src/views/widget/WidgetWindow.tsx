import { manifestFor, WidgetActionsContext, type WidgetActions } from "@berth/widgets";
import { useEffect, type CSSProperties, type MouseEvent } from "react";
import { intents } from "../../lib/ipc";
import { glassRadius, windowMargin } from "../../lib/surface";
import { useNow } from "../../lib/useNow";
import { useSnapshot } from "../../lib/useSnapshot";


/** What widgets may ask of the app; each call is fire-and-forget. */
const actions: WidgetActions = {
  openWidgetSettings: () => {
    void intents.openSettings("widgets").catch((error: unknown) => console.error("open_settings failed", error));
  },
  mediaCommand: (action) => {
    void intents.mediaCommand(action).catch((error: unknown) => console.error("media_command failed", error));
  },
  mediaArt: (id) => intents.mediaArt(id),
};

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
    void intents.openMenu(id).catch((error: unknown) => console.error("open_menu failed", error));
  };
}

/**
 * The view of one tile window: finds the tile in the snapshot, scales it by
 * the widget scale and renders its widget from the registry.
 * @param props - `id` of the tile this window shows.
 */
export function WidgetWindow({ id }: { id: number }) {
  const snapshot = useSnapshot();
  const now = useNow();
  const surface = snapshot?.settings.surface;
  // The glass rules of berth.css key off the root, which a tile window has to itself.
  useEffect(() => {
    if (surface) document.documentElement.dataset.surface = surface;
  }, [surface]);
  const tile = snapshot?.tiles.find((candidate) => candidate.id === id);
  const manifest = tile && manifestFor(tile.kind);
  if (!snapshot || !tile || !manifest) return null;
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
          <manifest.Component size={tile.size} data={manifest.select(snapshot)} now={now} />
        </WidgetActionsContext.Provider>
      </div>
    </div>
  );
}
