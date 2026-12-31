import { useLayoutEffect, type CSSProperties } from "react";
import type { BareParts, SettingsView, Surface } from "./snapshot";

/** Event Rust sends a popup window (the menu, the dock's preview) each time its glass goes on or off; the payload is a boolean. */
export const POPUP_GLASS_EVENT = "popup-glass";

/**
 * Puts the window's surface on the root as `data-surface`, which the surface rules of
 * `berth.css` key off; every window has its own root. Runs before the paint, like the glass
 * density, so the first frame after the snapshot never shows the opaque card. Follows later changes.
 * @param surface - The surface from the snapshot, or `undefined` until the first one.
 */
export function useRootSurface(surface: Surface | undefined): void {
  useLayoutEffect(() => {
    if (surface) document.documentElement.dataset.surface = surface;
  }, [surface]);
}

/**
 * The surface one part of the shell wears: always opaque, since Windows blurs nothing behind the
 * bar, the tiles and the dock. Their card keeps its shadow margin, as `berth-core` places it.
 */
const PART_SURFACE: Readonly<Record<keyof BareParts, Surface>> = { topbar: "opaque", widgets: "opaque", dock: "opaque" };

/**
 * The surface of the window that draws `part`.
 * @param settings - The settings from the snapshot, or `undefined` until the first one.
 * @param part - The part the window draws.
 * @returns Its surface, or `undefined` without settings.
 */
export function partSurface(settings: SettingsView | undefined, part: keyof BareParts): Surface | undefined {
  return settings && PART_SURFACE[part];
}

/**
 * Puts `data-bare` on the root of a window drawn without a background, which `bare.css` keys
 * off, and takes it off again. Runs before the paint, with the theme and the surface.
 * @param bare - Whether the window's part is bare, or `undefined` until the first snapshot.
 */
export function useRootBare(bare: boolean | undefined): void {
  useLayoutEffect(() => {
    document.documentElement.toggleAttribute("data-bare", bare === true);
  }, [bare]);
}

/** What an element wears to fade the part inside it, as React takes it; see {@link fadeAttributes}. */
export interface FadeAttributes {
  /** `--t`, the transparency from 0 to 1. */
  style: CSSProperties & { "--t": string };
  /** How far the part has faded; absent at 0 and 100. */
  "data-fade": "near" | "far" | undefined;
  /** Present at 100, « Sans fond ». */
  "data-bare": "" | undefined;
}

/**
 * What fades the bar, a tile or the dock at `pct`: `--t` and, between the two ends, `data-fade`,
 * which `fade.css` keys off: `near` up to 50 %, `far` above, where a picture under a tile is more
 * than half gone. At 100 it is `data-bare` instead (`bare.css`); at 0 neither, so the part is the
 * opaque one. A window wears them on its root ({@link useRootFade}); a preview, on an element of
 * class `berth-fade` that also carries `data-theme`.
 * @param pct - The part's transparency, 0 to 100.
 * @returns The attributes, to spread on an element.
 */
export function fadeAttributes(pct: number): FadeAttributes {
  return {
    style: { "--t": String(pct / 100) },
    "data-fade": pct <= 0 || pct >= 100 ? undefined : pct > 50 ? "far" : "near",
    "data-bare": pct >= 100 ? "" : undefined,
  };
}

/**
 * Fades the window's part, the bar, a tile or the dock: puts {@link fadeAttributes} on the root.
 * Runs before the paint, with the theme, so that no frame shows a card at the wrong strength.
 * @param pct - The part's transparency, 0 to 100, or `undefined` until the first snapshot.
 */
export function useRootFade(pct: number | undefined): void {
  useLayoutEffect(() => {
    const root = document.documentElement;
    const worn = pct === undefined ? undefined : fadeAttributes(pct);
    // An empty value takes the property off.
    root.style.setProperty("--t", worn?.style["--t"] ?? "");
    for (const name of ["data-fade", "data-bare"] as const) {
      const value = worn?.[name];
      if (value === undefined) root.removeAttribute(name);
      else root.setAttribute(name, value);
    }
  }, [pct]);
}

/**
 * Puts the glass density on the root as `--glass-k` (0 = the full glass at slider 100, 1 = every
 * tint at full strength), which `berth.css` and the dock and search sheets push each tint by. At
 * slider 0 the surface is opaque and no tint is read. Runs before the paint, like the theme and the
 * accent. With no value yet, `--glass-k` is 0; no surface is on the root until the first snapshot.
 * @param pct - The `glassPct` setting, 0 to 100, or `undefined` until the first snapshot.
 */
export function useRootGlass(pct: number | undefined): void {
  useLayoutEffect(() => {
    document.documentElement.style.setProperty("--glass-k", String((100 - (pct ?? 100)) / 100));
  }, [pct]);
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
  return surface === "translucent" ? "glass" : "pill";
}
