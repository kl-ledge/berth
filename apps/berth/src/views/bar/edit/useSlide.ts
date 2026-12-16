import { useLayoutEffect, useRef, type RefObject } from "react";
import { motionLevel } from "../../../lib/motion";
import { shifts } from "./reorder";

/** The chips' slide when they make room, in ms: the spec's 220 ms. */
const SLIDE_MS = 220;

/** `--ease-pop`'s value: WAAPI takes no CSS variable. */
const EASE_POP = "cubic-bezier(.34,1.3,.64,1)";

/**
 * The other chips sliding into their new places as a drag previews another order (FLIP):
 * after each change of `preview`, every chip but the dragged one is measured, and under
 * `data-motion="full"` the ones that moved glide from their former place in 220 ms on
 * `--ease-pop`. Under `reduced` and `none` they jump. Nothing runs where the element has no
 * `animate` (jsdom).
 * @param zone - The chips' zone.
 * @param preview - The order drawn.
 * @param dragged - The dragged chip's kind, left out, or `null`.
 * @param zoom - The strip's zoom: transforms inside it are in unzoomed px.
 */
export function useSlide(zone: RefObject<HTMLElement | null>, preview: readonly string[], dragged: string | null, zoom: number): void {
  const before = useRef<Record<string, number>>({});
  const key = preview.join("\n");
  useLayoutEffect(() => {
    const root = zone.current;
    if (!root) return;
    const chips = new Map<string, HTMLElement>();
    const after: Record<string, number> = {};
    for (const el of root.querySelectorAll<HTMLElement>(".berth-chip")) {
      const kind = el.dataset.kind;
      if (kind === undefined || kind === dragged) continue;
      chips.set(kind, el);
      after[kind] = el.getBoundingClientRect().left;
    }
    if (motionLevel() === "full") {
      for (const [kind, d] of Object.entries(shifts(before.current, after))) {
        const el = chips.get(kind);
        if (typeof el?.animate !== "function") continue;
        el.animate([{ transform: `translateX(${d / zoom}px)` }, { transform: "none" }], { duration: SLIDE_MS, easing: EASE_POP });
      }
    }
    before.current = after;
  }, [zone, key, dragged, zoom]);
}
