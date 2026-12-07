import { useLayoutEffect, type RefObject } from "react";

/** The least room kept between the name pill and the window's sides, in px. */
const EDGE = 4;

/**
 * How far to move a name pill from the centre of its icon so that it stays inside the
 * window. The dock window leaves only round(1.1 × icon) beyond the shell, less than half
 * of a long name, so the pills of the end icons shift inward instead of being cut.
 * @param center - The icon's centre, in px from the window's left side.
 * @param width - The pill's width.
 * @param viewport - The window's width.
 * @returns The horizontal offset in px: 0 when centred fits, positive to the right.
 * @example
 * tipShift(55, 170, 600); // 34: the pill now starts 4 px from the left side
 */
export function tipShift(center: number, width: number, viewport: number): number {
  const left = center - width / 2;
  const right = left + width;
  // The left margin wins when the pill is wider than the window.
  return Math.max(EDGE - left, Math.min(0, viewport - EDGE - right));
}

/**
 * Keeps the name pill of an icon inside the window, through the `--tip-shift` custom
 * property the pill's transform reads. It measures after every render (the icon's size
 * changes with the pointer) and again when the icon's size transition ends, since the
 * icons are still moving when React has just rendered.
 * @param icon - The icon's button.
 * @param tip - Its name pill.
 */
export function useTipClamp(icon: RefObject<HTMLElement | null>, tip: RefObject<HTMLElement | null>): void {
  useLayoutEffect(() => {
    const button = icon.current;
    const pill = tip.current;
    if (!button || !pill) return;
    const clamp = () => {
      const rect = button.getBoundingClientRect();
      // `offsetWidth` ignores the pill's own transform, which is being changed here.
      const shift = tipShift(rect.left + rect.width / 2, pill.offsetWidth, window.innerWidth);
      pill.style.setProperty("--tip-shift", `${shift}px`);
    };
    clamp();
    button.addEventListener("transitionend", clamp);
    return () => button.removeEventListener("transitionend", clamp);
  });
}
