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
 * element under it is the event's target. A drop from the list on the bar pins the icon,
 * a drop from the bar on the list or the chevron hides it, and any other drop does
 * nothing. Escape, the window losing the focus or a cancelled pointer end the gesture
 * without a drop; the listeners go with it, so no later release can apply it.
 * @returns The drag in progress and the function that follows a press.
 */
export function useTrayDrag(): TrayDragState {
  const [dragging, setDragging] = useState<TrayDrag | null>(null);
  const stopFollowing = useRef<(() => void) | null>(null);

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
      const zone = zoneOf(up.target);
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
