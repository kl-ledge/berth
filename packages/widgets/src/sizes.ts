import type { WidgetSize } from "./snapshot";

/** A tile's size in grid cells, columns then rows, 1 to 8 each: `"2x1"`. */
export type TileSize = `${number}x${number}`;

/**
 * Whether `value` is a tile size as Rust writes it.
 * @param value - Anything received over IPC.
 * @returns Whether it is one.
 */
export function isTileSize(value: unknown): value is TileSize {
  return typeof value === "string" && /^[1-8]x[1-8]$/.test(value);
}

/** The cells of the three sizes a widget of Berth is drawn at. */
const CELLS: Readonly<Record<WidgetSize, TileSize>> = { small: "1x1", wide: "2x1", large: "2x2" };

/**
 * The cells a size covers.
 * @param size - A size in cells, or one of the three names.
 * @returns Its columns and rows.
 */
export function cellsOf(size: TileSize | WidgetSize): { cols: number; rows: number } {
  const cells = size in CELLS ? CELLS[size as WidgetSize] : size;
  const [cols = 1, rows = 1] = cells.split("x").map(Number);
  return { cols, rows };
}

/**
 * The largest of the three named sizes that fits in a tile.
 * @param size - The tile's size.
 * @returns `large` from 2×2 up, else `wide` from two columns, else `small`.
 */
export function widgetSizeOf(size: TileSize): WidgetSize {
  const { cols, rows } = cellsOf(size);
  if (cols < 2) return "small";
  return rows < 2 ? "wide" : "large";
}

/** Sizes from smallest to largest. */
const ORDER: readonly WidgetSize[] = ["small", "wide", "large"];

/**
 * The size a widget is drawn at: the largest declared size that does not exceed
 * the tile's, or the smallest declared one when every declared size is larger.
 * @param declared - The sizes the widget supports.
 * @param actual - The size of the tile it sits in.
 * @returns The size to render at.
 */
export function renderSize(declared: readonly WidgetSize[], actual: WidgetSize): WidgetSize {
  const rank = (size: WidgetSize) => ORDER.indexOf(size);
  const sorted = [...declared].sort((a, b) => rank(a) - rank(b));
  const fitting = sorted.filter((size) => rank(size) <= rank(actual));
  return fitting[fitting.length - 1] ?? sorted[0] ?? actual;
}

/**
 * How a size is named in menus and pills: columns × rows.
 * @param size - The tile size.
 * @returns Its label, such as `2×1`.
 */
export function sizeLabel(size: TileSize): string {
  return size.replace("x", "×");
}
