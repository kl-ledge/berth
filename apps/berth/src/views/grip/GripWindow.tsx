import { isTileSize, sizeLabel, type TileSize } from "@berth/widgets";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState, type MouseEvent } from "react";
import { useRootAccent } from "../../lib/accent";
import { intents } from "../../lib/ipc";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useSnapshot } from "../../lib/useSnapshot";
import "./grip.css";

/** Event by which Rust reopens the handle on a tile; its payload is `{ id, count }`. */
export const GRIP_EVENT = "berth://size-grip";
/** Event by which Rust says the size the gesture gives, `{ size, fit }`, and `null` at its end. */
export const TARGET_EVENT = "berth://resize-target";

/** An opening of the handle: its tile, and a counter that tells it from the previous ones. */
interface Opening {
  id: number;
  count: number;
}

/** What the label adds to a size, by what the core says of it. */
const FITS = { ok: "", noRoom: " · pas la place", notAllowed: " · non prévue" } as const;

/** The size the gesture gives, and whether the tile can take it. */
interface Target {
  size: TileSize;
  fit: keyof typeof FITS;
}

/** Whether `payload` is the payload of {@link GRIP_EVENT}. */
function isOpening(payload: unknown): payload is Opening {
  if (typeof payload !== "object" || payload === null) return false;
  const { id, count } = payload as { id?: unknown; count?: unknown };
  return typeof id === "number" && typeof count === "number";
}

/** Whether `payload` is a size under the pointer, as {@link TARGET_EVENT} gives it during the gesture. */
function isTarget(payload: unknown): payload is Target {
  if (typeof payload !== "object" || payload === null) return false;
  const { size, fit } = payload as { size?: unknown; fit?: unknown };
  return isTileSize(size) && typeof fit === "string" && Object.hasOwn(FITS, fit);
}

/** Reports the pointer entering (`over`) or leaving the window, which outlives the handle the label replaces. */
function report(over: boolean) {
  void intents.sizeGripPointer(over).catch((error: unknown) => console.error("size_grip_pointer failed", error));
}

/** The handle: a primary press starts the gesture, which Rust follows to its end. */
function Handle({ id }: { id: number }) {
  const grab = (event: MouseEvent) => {
    if (event.button !== 0) return;
    event.preventDefault();
    void intents.resizeGrab(id).catch((error: unknown) => console.error("widget_resize_grab failed", error));
  };
  return (
    <div className="berth-grip" onMouseDown={grab}>
      <svg width="14" height="14" viewBox="0 0 24 24">
        <path d="M20 10v10H10M20 20L6 6" />
      </svg>
    </div>
  );
}

/**
 * The view of the one reusable resize handle window. Rust opens it hidden on a tile's corner
 * (the URL's `id` and `count` first, then {@link GRIP_EVENT}); once it listens and has drawn,
 * the view asks to be shown. During the gesture the same window is the label of the size under
 * the pointer ({@link TARGET_EVENT}). Hidden from assistive technology: the keyboard's way to
 * a size is the right-click menu.
 * @param props - The first opening: `id`, the tile, and its `count`.
 * @returns The handle, or the label while the tile is being resized.
 */
export function GripWindow({ id, count }: { id: number; count: number }) {
  const snapshot = useSnapshot();
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootMotion(snapshot?.settings.motion);
  const [opening, setOpening] = useState<Opening>({ id, count });
  const [target, setTarget] = useState<Target | null>(null);
  // Rust may answer `show_size_grip` with an event: it must find the listeners in place.
  const [listening, setListening] = useState(false);

  useEffect(() => {
    let live = true;
    const stops = [
      listen<unknown>(GRIP_EVENT, ({ payload }) => {
        if (isOpening(payload)) setOpening(payload);
      }),
      listen<unknown>(TARGET_EVENT, ({ payload }) => {
        if (payload === null || isTarget(payload)) setTarget(payload);
      }),
    ];
    void Promise.all(stops).then(() => {
      if (live) setListening(true);
    });
    return () => {
      live = false;
      for (const stop of stops) void stop.then((unlisten) => unlisten());
    };
  }, []);

  const drawn = snapshot !== null;
  useEffect(() => {
    if (!drawn || !listening) return;
    void intents.showSizeGrip(opening.id, opening.count).catch((error: unknown) => console.error("show_size_grip failed", error));
  }, [opening, drawn, listening]);

  if (!drawn) return null;
  return (
    <div className="berth-grip-window" aria-hidden="true" onPointerEnter={() => report(true)} onPointerLeave={() => report(false)}>
      {target ? (
        <span className="berth-grip-label">{sizeLabel(target.size) + FITS[target.fit]}</span>
      ) : (
        <Handle key={opening.count} id={opening.id} />
      )}
    </div>
  );
}
