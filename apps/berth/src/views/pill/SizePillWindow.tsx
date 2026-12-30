import { SIZE_LABELS } from "@berth/widgets";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState, type CSSProperties, type MouseEvent } from "react";
import { useRootAccent } from "../../lib/accent";
import { intents } from "../../lib/ipc";
import { useRootMotion } from "../../lib/motion";
import type { Snapshot, TileView, WidgetSize } from "../../lib/snapshot";
import { glassRadius, POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useRootTheme } from "../../lib/theme";
import { useGlass } from "../../lib/useGlass";
import { useSnapshot } from "../../lib/useSnapshot";
import { NO_ROOM, offeredSizes } from "../menu/sizes";
import "./pill.css";

/** Event by which Rust reopens the size pill on a tile; its payload is `{ id, count }`. */
export const PILL_EVENT = "berth://size-pill";

/** An opening of the pill: the tile it sizes, and a counter that tells it from the previous ones. */
interface Opening {
  id: number;
  count: number;
}

/** Whether `payload` is the payload of {@link PILL_EVENT}. */
function isOpening(payload: unknown): payload is Opening {
  if (typeof payload !== "object" || payload === null) return false;
  const { id, count } = payload as { id?: unknown; count?: unknown };
  return typeof id === "number" && typeof count === "number";
}

/** Reports the pointer entering (`over`) or leaving the pill. */
function report(over: boolean) {
  void intents.sizePillPointer(over).catch((error: unknown) => console.error("size_pill_pointer failed", error));
}

/** Keeps the focus where it is: the pill is never activated, the keyboard keeps the right-click menu. */
function keepFocus(event: MouseEvent) {
  event.preventDefault();
}

/**
 * The pill's card: one button per size the widget declares, the tile's own pressed, a size
 * without a free cell disabled with {@link NO_ROOM}. A click on another size resizes the
 * tile; the pill stays.
 */
function SizePill({ tile, snapshot }: { tile: TileView; snapshot: Snapshot }) {
  const choose = (size: WidgetSize) => {
    if (size === tile.size || !tile.canGrow.includes(size)) return;
    void intents.resize(tile.id, size).catch((error: unknown) => console.error("widget_resize failed", error));
  };
  return (
    <div className="berth-pill" onPointerEnter={() => report(true)} onPointerLeave={() => report(false)}>
      {offeredSizes(snapshot, tile).map((size) => {
        const room = tile.canGrow.includes(size);
        return (
          <button
            key={size}
            type="button"
            aria-label={`Taille ${SIZE_LABELS[size]}`}
            aria-pressed={size === tile.size}
            aria-disabled={!room}
            title={room ? undefined : NO_ROOM}
            tabIndex={-1}
            onMouseDown={keepFocus}
            onClick={() => choose(size)}
          >
            {SIZE_LABELS[size]}
          </button>
        );
      })}
    </div>
  );
}

/**
 * The view of the one reusable size pill window (spec lot C § 1). Rust opens it hidden on a
 * tile (the URL's `id` and `count` first, then {@link PILL_EVENT}); once it listens and has
 * drawn that tile's sizes, the view asks to be shown with its card's size, and Rust puts the
 * window on the tile's bottom edge without activating it. The card is drawn afresh at each
 * opening, so that its entrance plays again.
 * @param props - The first opening: `id`, the tile, and its `count`.
 * @returns The pill of the latest opening.
 */
export function SizePillWindow({ id, count }: { id: number; count: number }) {
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.glassPct);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(POPUP_GLASS_EVENT, intents.popupGlass);
  const [opening, setOpening] = useState<Opening>({ id, count });
  // Rust may answer `show_size_pill` with an opening event: it must find the listener in place.
  const [listening, setListening] = useState(false);
  const frame = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let live = true;
    const unlisten = listen<unknown>(PILL_EVENT, (event) => {
      if (isOpening(event.payload)) setOpening(event.payload);
    });
    void unlisten.then(() => {
      if (live) setListening(true);
    });
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, []);

  const tile = snapshot?.tiles.find((candidate) => candidate.id === opening.id);
  const drawn = tile !== undefined;
  useEffect(() => {
    if (!drawn || !listening) return;
    const box = frame.current?.firstElementChild?.getBoundingClientRect();
    const card = { width: Math.ceil(box?.width ?? 0), height: Math.ceil(box?.height ?? 0) };
    void intents.showSizePill(opening.id, opening.count, card).catch((error: unknown) => console.error("show_size_pill failed", error));
  }, [opening, drawn, listening]);

  return (
    <div ref={frame} data-glass={glass ? "on" : undefined} style={{ "--glass-radius": glassRadius(100) } as CSSProperties}>
      {snapshot && tile ? <SizePill key={opening.count} tile={tile} snapshot={snapshot} /> : null}
    </div>
  );
}
