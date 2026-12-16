import type { SettingsPage } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";

/** The drawing's size, in preview pixels (origin at its top left corner). */
export const PREVIEW = { width: 440, height: 266 } as const;

/** A rectangle in preview pixels. */
export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** A clickable part of the drawing. */
export type Zone = "appearance" | "topbar" | "dock" | "widgets" | "windows";

/** Everything the preview draws, in preview pixels. */
export interface PreviewGeometry {
  barH: number;
  chips: { kind: string; w: number; accent: boolean }[];
  /** Always four. */
  tiles: Rect[];
  win: Rect;
  dock: { icon: number; gap: number; h: number; bottom: number; hidden: boolean };
  zones: Record<Zone, Rect>;
}

/** Tiles as `[column, row, columns, rows]` on the preview's grid. */
const TILES = [
  [0, 0, 1, 1],
  [1, 0, 2, 1],
  [0, 1, 2, 2],
  [2, 1, 1, 1],
] as const;

/**
 * Lays the preview out from the settings, after the mockup's `renderVals`.
 * @param settings - The settings snapshot.
 * @param barKinds - The bar widgets to draw as chips, in bar order.
 * @returns The geometry of every element and zone.
 */
export function previewGeometry(settings: SettingsView, barKinds: readonly string[]): PreviewGeometry {
  const barH = Math.round((9 * settings.barPct) / 100) + 6;
  const chips = barKinds.map((kind) => ({ kind, w: kind === "music" ? 34 : 22, accent: kind === "music" }));
  const tw = Math.round((34 * settings.widgetPct) / 100);
  const tiles = TILES.map(([c, r, cw, ch]) => ({
    x: 8 + c * (tw + 4),
    y: barH + 2 + r * (tw + 4),
    w: cw * tw + (cw - 1) * 4,
    h: ch * tw + (ch - 1) * 4,
  }));
  const win = { x: 170, y: barH + 24, w: 200, h: 128 };
  const icon = Math.round((12 * settings.dockPct) / 100);
  const h = icon + 8;
  const hidden = settings.dockHide === "always";
  const dock = { icon, gap: Math.round(settings.dockGap / 4), h, bottom: hidden ? -Math.round(h / 2) : 6, hidden };
  const gap = settings.windowGap;
  return {
    barH,
    chips,
    tiles,
    win,
    dock,
    zones: {
      topbar: { x: 2, y: 1, w: 436, h: barH },
      appearance: { x: 4, y: barH + 2, w: 432, h: 214 },
      widgets: { x: 4, y: barH - 2, w: 3 * tw + 20, h: 3 * tw + 20 },
      windows: { x: 170 - gap / 2 - 2, y: win.y - 4, w: 200 + gap + 4, h: 136 },
      dock: { x: 130, y: PREVIEW.height - 2 - (h + 10), w: 180, h: h + 10 },
    },
  };
}

/**
 * The zone that shows `page` as chosen.
 * @param page - The settings page on show.
 * @returns Its own zone, Widgets for a widget's configuration, none for Général and À propos.
 */
export function zoneOf(page: SettingsPage): Zone | null {
  switch (page) {
    case "appearance":
    case "topbar":
    case "dock":
    case "windows":
      return page;
    case "widgets":
    case "weather":
    case "aircraft":
    case "lol":
      return "widgets";
    default:
      return null;
  }
}
