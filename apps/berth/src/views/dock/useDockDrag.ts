import { useCallback, useEffect, useRef, useState, type MouseEvent, type PointerEvent } from "react";
import { intents } from "../../lib/ipc";
import type { AppKey, DockItemView } from "../../lib/snapshot";
import { send } from "../bar/send";
import { dragLayout, type Rest } from "./reorder";

/** How far the pointer goes, button held, before a press becomes a drag; less is a click. */
const THRESHOLD = 4;
/** How long a drop holds the dock as it was dropped, if no snapshot comes. */
const SETTLE_MS = 1000;

/** A left press on an app that may become a drag. */
interface Press {
  key: AppKey;
  pointerId: number;
  x: number;
  y: number;
}

/** The gesture as rendered. */
interface Drag {
  key: AppKey;
  /** The pointer, in logical px from the shell's left edge. */
  x: number;
  /**
   * The items when the drop was sent, `null` while the button is held. A dropped gesture
   * keeps its layout until the next snapshot reorders the dock, so nothing flickers back.
   */
  dropped: DockItemView[] | null;
}

/** The pointer handlers that run a drag; they go on the dock's shell. */
export interface DragHandlers {
  /** Notes a left press on an app. */
  onPointerDown: (event: PointerEvent<HTMLElement>) => void;
  /** Starts the drag past the threshold, then moves it. */
  onPointerMove: (event: PointerEvent<HTMLElement>) => void;
  /** Drops. */
  onPointerUp: (event: PointerEvent<HTMLElement>) => void;
  /** Cancels: the system took the pointer. */
  onPointerCancel: () => void;
  /** Cancels a drag whose pointer capture went away without a release. */
  onLostPointerCapture: () => void;
  /** Swallows the click that ends a drag. */
  onClickCapture: (event: MouseEvent<HTMLElement>) => void;
}

/** What {@link useDockDrag} gives the dock. */
export interface DockDrag {
  /** The app being dragged, button held; `null` otherwise. */
  dragging: AppKey | null;
  /** Where it would land, as `dock_move` takes it; `null` when it would not move. */
  slot: number | null;
  /** How far each slot is moved sideways, in logical px; `null` when the dock is at rest. */
  offsets: number[] | null;
  /** To spread on the shell. */
  handlers: DragHandlers;
}

/** The pointer's x in logical px from the left edge of the element that handles it. */
const shellX = (event: PointerEvent<HTMLElement>) => event.clientX - event.currentTarget.getBoundingClientRect().left;

/**
 * Reorders the dock by drag. A left press on an app that moves 4 px or more becomes a
 * drag; under that it stays a click. The shell captures the pointer, so the gesture goes
 * on outside the window's hover rectangle. The release sends `dock_move` with the slot
 * (a running app dropped among the pinned ones is pinned there, by the core) and swallows
 * the click it would make; Escape or a lost pointer cancels.
 * @param items - The dock's slots.
 * @param rest - The dock's sizes at rest: the magnifier rests during a drag.
 * @returns The gesture's state and the shell's handlers.
 * @example
 * ```tsx
 * const drag = useDockDrag(items, { base: 32, gap: 12 });
 * return <div className="berth-dock-shell" {...drag.handlers} />;
 * ```
 */
export function useDockDrag(items: DockItemView[], rest: Rest): DockDrag {
  const [drag, setDrag] = useState<Drag | null>(null);
  const press = useRef<Press | null>(null);
  const live = useRef(false);
  const eat = useRef(false);
  const captor = useRef<{ element: HTMLElement; pointerId: number } | null>(null);

  const cancel = useCallback(() => {
    press.current = null;
    live.current = false;
    setDrag(null);
    const held = captor.current;
    captor.current = null;
    if (held?.element.hasPointerCapture(held.pointerId)) held.element.releasePointerCapture(held.pointerId);
  }, []);

  const holding = drag !== null && drag.dropped === null;
  useEffect(() => {
    if (!holding) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      cancel();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [holding, cancel]);

  const dropped = drag?.dropped ?? null;
  useEffect(() => {
    if (!dropped) return;
    const timer = setTimeout(() => setDrag((now) => (now?.dropped === dropped ? null : now)), SETTLE_MS);
    return () => clearTimeout(timer);
  }, [dropped]);

  // A new snapshot after the drop shows the new order: the held layout is done.
  const shown = drag && (drag.dropped === null || drag.dropped === items) ? drag : null;
  const layout = shown ? dragLayout(items, rest, shown.key, shown.x) : null;

  const handlers: DragHandlers = {
    onPointerDown: (event) => {
      eat.current = false;
      if (event.button !== 0) return;
      const key = (event.target as Element).closest<HTMLElement>("button.dk")?.dataset.slot;
      // The pending UAC prompt is no app: it takes no place in the dock's order.
      const prompt = items.some((item) => item.kind === "app" && item.key === key && item.prompt);
      press.current = key && !prompt ? { key, pointerId: event.pointerId, x: event.clientX, y: event.clientY } : null;
    },
    onPointerMove: (event) => {
      const start = press.current;
      if (start?.pointerId !== event.pointerId) return;
      // Released where the shell did not see it (a flick out of the window): the press is over.
      if ((event.buttons & 1) === 0) {
        cancel();
        return;
      }
      if (!live.current) {
        if (Math.hypot(event.clientX - start.x, event.clientY - start.y) < THRESHOLD) return;
        live.current = true;
        eat.current = true;
        event.currentTarget.setPointerCapture(event.pointerId);
        captor.current = { element: event.currentTarget, pointerId: event.pointerId };
      }
      setDrag({ key: start.key, x: shellX(event), dropped: null });
    },
    onPointerUp: (event) => {
      if (eat.current) setTimeout(() => (eat.current = false), 0);
      const start = press.current;
      press.current = null;
      if (!live.current || !start) return;
      live.current = false;
      captor.current = null;
      const x = shellX(event);
      const { slot } = dragLayout(items, rest, start.key, x);
      const from = items.filter((item) => item.kind === "app" && item.pinned).findIndex((item) => item.kind === "app" && item.key === start.key);
      if (slot === null || slot === from) {
        setDrag(null);
        return;
      }
      send("dock_move", intents.dockMove(start.key, slot));
      setDrag({ key: start.key, x, dropped: items });
    },
    onPointerCancel: () => cancel(),
    onLostPointerCapture: () => {
      if (live.current) cancel();
    },
    onClickCapture: (event) => {
      if (!eat.current) return;
      eat.current = false;
      event.stopPropagation();
      event.preventDefault();
    },
  };

  return {
    dragging: drag && drag.dropped === null ? drag.key : null,
    slot: layout?.slot ?? null,
    offsets: layout?.offsets ?? null,
    handlers,
  };
}
