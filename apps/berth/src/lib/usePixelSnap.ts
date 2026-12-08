import { useEffect, useLayoutEffect, useRef, type RefObject } from "react";
import { snapShift } from "./pixels";
import { useDevicePixelRatio } from "./useDevicePixelRatio";

/**
 * Keeps an element's content on device pixels: `apply` receives the shift, in device
 * pixels, that {@link snapShift} gives for the element's position, after a call with
 * `(0, 0)` so that the element is measured unmoved. It runs after each render and
 * whenever an ancestor changes size (the clock's width moves the status group) or the
 * window does.
 * @param ref - The element whose position counts.
 * @param apply - Moves its content; called with device pixels, `(0, 0)` for none.
 */
export function usePixelSnap(ref: RefObject<Element | null>, apply: (x: number, y: number) => void): void {
  const ratio = useDevicePixelRatio();
  // The latest `apply`, so that the observers below need not be rebuilt each render.
  const latest = useRef(apply);
  useLayoutEffect(() => {
    latest.current = apply;
  });

  // Every render: a new readout may have changed a neighbour's width.
  useLayoutEffect(() => snap(ref.current, ratio, latest.current));

  useEffect(() => {
    const element = ref.current;
    if (!element || typeof ResizeObserver !== "function") return;
    const again = () => snap(element, ratio, latest.current);
    const observer = new ResizeObserver(again);
    for (let node = element.parentElement; node; node = node.parentElement) observer.observe(node);
    window.addEventListener("resize", again);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", again);
    };
  }, [ref, ratio]);
}

/**
 * Takes the shift off, measures the element, and applies the new shift.
 * @param element - The element, or `null` before it is mounted.
 * @param ratio - The screen's device pixel ratio.
 * @param apply - See {@link usePixelSnap}.
 */
function snap(element: Element | null, ratio: number, apply: (x: number, y: number) => void): void {
  if (!element) return;
  apply(0, 0);
  const box = element.getBoundingClientRect();
  const [x, y] = [snapShift(box.left, ratio), snapShift(box.top, ratio)];
  if (x !== 0 || y !== 0) apply(x, y);
}
