import { useCallback, useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import { intents } from "../../../lib/ipc";
import { send } from "../send";

/** Where a notification icon lives: pinned in the bar, or in the hidden list. */
export type TrayZone = "bar" | "hidden";

/** The icon being dragged and the zone it left. */
export interface TrayDrag {
  /** The icon's key. */
  key: string;
  /** The zone the drag started from. */
  from: TrayZone;
}

/** The drag in progress and how to start one. */
export interface TrayDragState {
  /** The drag in progress, `null` when none is (or while the press is still a click). */
  dragging: TrayDrag | null;
  /**
   * Follows a press on an icon: past {@link DRAG_THRESHOLD} it becomes a drag, below
   * it stays a click.
   * @param event - The `pointerdown`; only the primary button starts anything.
   * @param key - The pressed icon's key.
   * @param from - The zone of the pressed icon.
   */
  start: (event: ReactPointerEvent, key: string, from: TrayZone) => void;
}

/** Movement in CSS pixels after which a press is a drag rather than a click. */
export const DRAG_THRESHOLD = 4;

/**
 * A zone outside the window, over a stretch of its edge: from `from` to `to` (CSS px from
 * the window's left edge), the whole edge when they are left out.
 */
export interface TrayEdge {
  /** The zone there. */
  zone: TrayZone;
  /** The stretch's left end, inclusive. */
  from?: number;
  /** The stretch's right end, inclusive. */
  to?: number;
}

/**
 * The zones that lie outside the window, past its top edge (`above`) or its bottom edge
 * (`below`): the bar strip above the panel window, the tray list under the bar window.
 * The pointer is still followed past the window while its button is down.
 */
export interface TrayEdges {
  /** The zone over the window's top edge. */
  above?: TrayEdge;
  /** The zone under the window's bottom edge. */
  below?: TrayEdge;
}

/** The zone of `edge` at `x`, if `x` lies on its stretch. */
function onStretch(x: number, edge: TrayEdge | undefined): TrayZone | null {
  if (edge === undefined) return null;
  if (x < (edge.from ?? -Infinity) || x > (edge.to ?? Infinity)) return null;
  return edge.zone;
}

/** The zone a release at (`x`, `y`) (CSS px from the window's top left) falls in outside the window, if any. */
function edgeZone(x: number, y: number, edges: TrayEdges): TrayZone | null {
  if (y < 0) return onStretch(x, edges.above);
  if (y > window.innerHeight) return onStretch(x, edges.below);
  return null;
}

/** The drop zone that holds `target`: the closest element with a `data-tray-zone`. */
function zoneOf(target: EventTarget | null): TrayZone | null {
  if (!(target instanceof Element)) return null;
  const zone = target.closest<HTMLElement>("[data-tray-zone]")?.dataset.trayZone;
  return zone === "bar" || zone === "hidden" ? zone : null;
}

/**
 * Drops the click the browser sends right after a release: once a press became a drag,
 * that click is no click on an icon. Mouse events of one release share a task, so the
 * guard is gone by the next one.
 */
function swallowNextClick(): void {
  const stop = (event: Event) => {
    event.stopPropagation();
    event.preventDefault();
  };
  window.addEventListener("click", stop, { capture: true, once: true });
  setTimeout(() => window.removeEventListener("click", stop, { capture: true }), 0);
}

/**
 * Pin and hide by dragging, with pointer events rather than HTML drag and drop (whose
 * ghost image and drop effects the webview draws its own way). The zones are elements
 * marked `data-tray-zone="bar"` or `"hidden"`; the pointer is not captured, so the
 * element under it is the event's target. The list and the pinned icons live in two
 * windows (the panel's and the bar's), so a release past the window's top or bottom edge
 * falls in the zone `edges` names there. A drop from the list on the bar pins the icon,
 * a drop from the bar on the list or the chevron hides it, and any other drop does
 * nothing. Escape, the window losing the focus or a cancelled pointer end the gesture
 * without a drop; the listeners go with it, so no later release can apply it.
 * @param edges - The zones outside the window, read at the release.
 * @returns The drag in progress and the function that follows a press.
 */
export function useTrayDrag(edges: TrayEdges = {}): TrayDragState {
  const [dragging, setDragging] = useState<TrayDrag | null>(null);
  const stopFollowing = useRef<(() => void) | null>(null);
  const outside = useRef(edges);
  useEffect(() => {
    outside.current = edges;
  });

  useEffect(() => () => stopFollowing.current?.(), []);

  const start = useCallback((event: ReactPointerEvent, key: string, from: TrayZone) => {
    if (event.button !== 0) return;
    stopFollowing.current?.();
    const x = event.clientX;
    const y = event.clientY;
    let moved = false;

    const end = () => {
      document.removeEventListener("pointermove", onMove);
      document.removeEventListener("pointerup", onUp);
      document.removeEventListener("pointercancel", end);
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("blur", end);
      stopFollowing.current = null;
      setDragging(null);
    };
    const onMove = (move: PointerEvent) => {
      if (!moved && Math.hypot(move.clientX - x, move.clientY - y) < DRAG_THRESHOLD) return;
      if (!moved) {
        moved = true;
        setDragging({ key, from });
      }
    };
    // Escape abandons the gesture, and only that: the open list stays.
    const onKey = (press: KeyboardEvent) => {
      if (press.key !== "Escape") return;
      press.preventDefault();
      press.stopPropagation();
      end();
    };
    const onUp = (up: PointerEvent) => {
      end();
      if (!moved) return;
      swallowNextClick();
      const zone = edgeZone(up.clientX, up.clientY, outside.current) ?? zoneOf(up.target);
      if (zone !== null && zone !== from) send("tray_pin", intents.trayPin(key, zone === "bar"));
    };

    document.addEventListener("pointermove", onMove);
    document.addEventListener("pointerup", onUp);
    document.addEventListener("pointercancel", end);
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("blur", end);
    stopFollowing.current = end;
  }, []);

  return { dragging, start };
}
