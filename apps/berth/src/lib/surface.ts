import { useEffect } from "react";
import type { Surface } from "./snapshot";

/** Event Rust sends a popup window (the menu, the dock's preview) each time its glass goes on or off; the payload is a boolean. */
export const POPUP_GLASS_EVENT = "popup-glass";

/**
 * Puts the window's surface on the root as `data-surface`, which the surface rules of
 * `berth.css` key off; each tile and bar window has its own root. Follows later changes.
 * @param surface - The surface from the snapshot, or `undefined` until the first one.
 */
export function useRootSurface(surface: Surface | undefined): void {
  useEffect(() => {
    if (surface) document.documentElement.dataset.surface = surface;
  }, [surface]);
}

/**
 * Where the card sits in its tile window, at 100 % scale (logical px). Mirrors
 * `berth-core::layout::window_margin`: an opaque card keeps a margin for its shadow;
 * a glass card's window is the card alone, since Windows blurs the whole window.
 * @param surface - The tile surface.
 * @returns The left and top margin.
 */
export function windowMargin(surface: Surface): { left: number; top: number } {
  return surface === "opaque" ? { left: 6, top: 2 } : { left: 0, top: 0 };
}

/**
 * Bench tool: reads the `theme` URL parameter that the app adds to a tile or bar window
 * under `BERTH_THEME_TRIAL`, and puts it on the root as `data-theme`.
 * @param search - The window's query string.
 * @param root - The document root.
 * @returns Whether the theme was forced, in which case the system theme must not be followed.
 */
export function applyBenchTheme(search: string, root: HTMLElement): boolean {
  const theme = new URLSearchParams(search).get("theme");
  if (theme !== "dark" && theme !== "light") return false;
  root.dataset.theme = theme;
  return true;
}

/**
 * Corner radius of a glass card, inside the tile's widget zoom. DWM rounds the window
 * at 8 logical px whatever the widget scale, so the card's radius undoes the zoom to
 * match it: 8 px at 100 %, 5.33 px at 150 % (8 px once zoomed).
 * @param widgetPct - The widget scale in percent.
 * @returns A CSS length for `--glass-radius`.
 */
export function glassRadius(widgetPct: number): string {
  return `${800 / widgetPct}px`;
}

/**
 * The dock shell's shape under `surface`: DWM's 8 px glass card over the plate under a
 * glass surface, else the 22 px pill, also before the first snapshot says which.
 * @param surface - The surface from the snapshot, or `undefined` until the first one.
 * @returns The shell's `data-shape`.
 */
export function shellShape(surface: Surface | undefined): "glass" | "pill" {
  return surface === "translucent" || surface === "liquid" ? "glass" : "pill";
}
