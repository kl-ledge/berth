import { useEffect, type KeyboardEvent, type RefObject } from "react";

/** What Tab stops on inside a bar panel, in document order. */
export const PANEL_TAB_STOPS = 'button:not([disabled]):not([tabindex="-1"]), input:not([disabled]), [tabindex="0"]';

/**
 * Calls `onOutside` on a press outside the panel, except on a bar button with a popup
 * (`aria-haspopup`), whose own click closes the panel or switches to another one.
 * @param panel - The panel's root.
 * @param onOutside - What a press outside does.
 */
export function usePressOutside(panel: RefObject<HTMLElement | null>, onOutside: () => void): void {
  useEffect(() => {
    const onPress = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Element)) return;
      if (panel.current?.contains(target) || target.closest("[aria-haspopup]")) return;
      onOutside();
    };
    document.addEventListener("pointerdown", onPress, true);
    return () => document.removeEventListener("pointerdown", onPress, true);
  }, [panel, onOutside]);
}

/**
 * Keeps Tab and Shift+Tab inside the panel: past the last stop to the first, before the
 * first (or from the panel itself) to the last. Other keys pass through.
 * @param event - A key press on the panel's root.
 */
export function cycleTab(event: KeyboardEvent<HTMLElement>): void {
  if (event.key !== "Tab") return;
  const stops = Array.from(event.currentTarget.querySelectorAll<HTMLElement>(PANEL_TAB_STOPS));
  const first = stops[0];
  const last = stops.at(-1);
  if (!first || !last) return;
  const active = document.activeElement;
  if (event.shiftKey && (active === first || active === event.currentTarget)) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && active === last) {
    event.preventDefault();
    first.focus();
  }
}
