import { useEffect, useRef, useState, type PointerEvent } from "react";
import { clampLeft, previewOrder, sameOrder, slots } from "./reorder";

/** The gap between two chips, in CSS px before the strip's zoom (`.berth-bar-widgets[data-editing]`). */
export const CHIP_GAP = 8;

/** The zone's inner padding on each side, in CSS px before the strip's zoom. */
const ZONE_PAD = 12;

/** How far the pointer goes before a press becomes a drag, in px, as the tray's drags. */
const DRAG_THRESHOLD = 4;

/** The chip being dragged, as the zone draws it. */
export interface ChipDrag {
  /** The dragged chip's kind. */
  kind: string;
  /** How far the chip is drawn from its slot, in the strip's unzoomed px. */
  dx: number;
  /** The slot's left edge from the zone's padding edge, in unzoomed px: where the ghost lies. */
  ghostLeft: number;
  /** The chip's width, in unzoomed px. */
  width: number;
}

/** What {@link useChipDrag} needs. */
export interface ChipDragOptions {
  /** The chips' kinds in the settings' order. */
  order: readonly string[];
  /** The strip's zoom (`barPct / 100`). */
  zoom: number;
  /**
   * The snapshot's settings, compared by identity: a dropped order stays drawn until the
   * next snapshot, which either carries it or puts the chips back.
   */
  source: object;
  /** Called once on a release that changed the order, with the new order. */
  onDrop: (order: string[]) => void;
}

/** The pointer handlers of one chip. */
export interface ChipHandlers {
  onPointerDown: (event: PointerEvent<HTMLElement>) => void;
  onPointerMove: (event: PointerEvent<HTMLElement>) => void;
  onPointerUp: (event: PointerEvent<HTMLElement>) => void;
  onPointerCancel: (event: PointerEvent<HTMLElement>) => void;
  onLostPointerCapture: (event: PointerEvent<HTMLElement>) => void;
}

/** What a press measured, kept until the release. */
interface Press {
  kind: string;
  pointerId: number;
  startX: number;
  grab: number;
  widths: Record<string, number>;
  start: number;
  /** The zone's padding box (`left`, `right`), its border-box left (`origin`) and border width (`inset`, unzoomed). */
  zone: { left: number; right: number; origin: number; inset: number };
  started: boolean;
  preview: string[];
  /** The order drawn at the press (a held drop's, else the snapshot's): what a release is compared with. */
  from: readonly string[];
  /** The snapshot's order at the press: a drag whose order changes under it is dropped. */
  base: readonly string[];
}

/**
 * The live drag (`drag` set, valid while the snapshot's order is `base`), or the order a
 * drop sent (`drag` null, valid while the snapshot is still `source`).
 */
type Live = { preview: string[]; drag: ChipDrag | null; base: readonly string[]; source: object };

/**
 * The bar's chips dragged sideways to reorder them. A press past 4 px starts a drag; each
 * move previews the order the chip would drop into (D6's {@link previewOrder}); the release
 * calls `onDrop` once when that order differs from the one drawn at the press; a cancel, a lost pointer
 * capture or the window losing the focus drops nothing. The dropped order stays drawn
 * until the next snapshot, so the chips do not jump back while Rust saves it, and is
 * forgotten then, whatever that snapshot holds.
 * @param options - See {@link ChipDragOptions}.
 * @returns `preview`, the order to draw; `drag`, the dragged chip or `null`; `bind(kind)`, a chip's handlers.
 */
export function useChipDrag({ order, zoom, source, onDrop }: ChipDragOptions): {
  preview: readonly string[];
  drag: ChipDrag | null;
  bind: (kind: string) => ChipHandlers;
} {
  const press = useRef<Press | null>(null);
  const [live, setLive] = useState<Live | null>(null);
  // A held drop lasts until the next snapshot; a drag, while the order under it holds.
  const stale = live !== null && (live.drag === null ? live.source !== source : !sameOrder(live.base, order));
  if (stale) setLive(null);
  const current = stale ? null : live;

  const reset = () => {
    press.current = null;
    setLive(null);
  };

  useEffect(() => {
    const onBlur = () => {
      if (press.current === null) return;
      press.current = null;
      setLive(null);
    };
    window.addEventListener("blur", onBlur);
    return () => window.removeEventListener("blur", onBlur);
  }, []);

  const bind = (kind: string): ChipHandlers => ({
    onPointerDown: (event) => {
      if (event.button !== 0) return;
      if (event.target instanceof Element && event.target.closest(".berth-chip-x")) return;
      const zoneEl = event.currentTarget.closest<HTMLElement>(".berth-bar-widgets");
      if (!zoneEl) return;
      const widths: Record<string, number> = {};
      let start = Number.POSITIVE_INFINITY;
      for (const el of zoneEl.querySelectorAll<HTMLElement>(".berth-chip:not([data-leaving])")) {
        const rect = el.getBoundingClientRect();
        const chipKind = el.dataset.kind;
        if (chipKind === undefined) continue;
        widths[chipKind] = rect.width;
        start = Math.min(start, rect.left);
      }
      const rect = event.currentTarget.getBoundingClientRect();
      const zone = zoneEl.getBoundingClientRect();
      press.current = {
        kind,
        pointerId: event.pointerId,
        startX: event.clientX,
        grab: event.clientX - rect.left,
        widths,
        start: Number.isFinite(start) ? start : zone.left,
        zone: {
          left: zone.left + (zoneEl.clientLeft + ZONE_PAD) * zoom,
          right: zone.right - (zoneEl.clientLeft + ZONE_PAD) * zoom,
          origin: zone.left,
          inset: zoneEl.clientLeft,
        },
        started: false,
        preview: [...(current?.preview ?? order)],
        from: current?.preview ?? order,
        base: order,
      };
      event.currentTarget.setPointerCapture?.(event.pointerId);
    },
    onPointerMove: (event) => {
      const p = press.current;
      if (!p || p.pointerId !== event.pointerId) return;
      if (!sameOrder(p.base, order)) {
        reset();
        return;
      }
      if (!p.started && Math.abs(event.clientX - p.startX) <= DRAG_THRESHOLD) return;
      p.started = true;
      const width = p.widths[p.kind] ?? 0;
      const left = clampLeft(event.clientX - p.grab, width, p.zone);
      p.preview = previewOrder(p.preview, p.widths, p.start, CHIP_GAP * zoom, p.kind, left, p.zone);
      const slotLeft = slots(p.preview, p.widths, p.start, CHIP_GAP * zoom).find((slot) => slot.kind === p.kind)?.left ?? left;
      setLive({
        preview: p.preview,
        base: order,
        source,
        drag: { kind: p.kind, dx: (left - slotLeft) / zoom, ghostLeft: (slotLeft - p.zone.origin) / zoom - p.zone.inset, width: width / zoom },
      });
    },
    onPointerUp: (event) => {
      const p = press.current;
      if (!p || p.pointerId !== event.pointerId) return;
      press.current = null;
      if (p.started && sameOrder(p.base, order) && !sameOrder(p.preview, p.from)) {
        onDrop(p.preview);
        setLive({ preview: p.preview, base: order, source, drag: null });
      } else {
        setLive(null);
      }
    },
    onPointerCancel: (event) => {
      if (press.current?.pointerId === event.pointerId) reset();
    },
    // After a release `press` is already null. Mid-drag, a capture the browser dropped while
    // the button is still down on a chip still in the page is taken back; otherwise the drag ends.
    onLostPointerCapture: (event) => {
      if (press.current?.pointerId !== event.pointerId) return;
      const chip = event.currentTarget;
      if (event.buttons !== 0 && chip.isConnected && typeof chip.setPointerCapture === "function") {
        chip.setPointerCapture(event.pointerId);
        return;
      }
      reset();
    },
  });

  return { preview: current?.preview ?? order, drag: current?.drag ?? null, bind };
}
