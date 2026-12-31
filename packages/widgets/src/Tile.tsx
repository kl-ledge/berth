import type { CSSProperties, ReactNode } from "react";
import { cellsOf, type TileSize } from "./sizes";
import type { WidgetSize } from "./snapshot";

/** Width of one grid cell in logical pixels. */
export const CELL_W = 142;
/** Height of one grid cell in logical pixels. */
export const CELL_H = 150;
/** Gap between two cells in logical pixels. */
export const GUTTER = 14;

/**
 * Pixel size of a tile at 100 % scale.
 * @param size - The tile size.
 * @returns Its width and height in logical pixels.
 */
export function tileDimensions(size: TileSize | WidgetSize): { width: number; height: number } {
  const { cols, rows } = cellsOf(size);
  return { width: cols * (CELL_W + GUTTER) - GUTTER, height: rows * (CELL_H + GUTTER) - GUTTER };
}

/**
 * The card every widget is drawn on: size, radius, surface and padding.
 * Its look (colour, border, shadow) comes from the `berth-tile` class.
 * @param props - The tile size, an optional CSS padding (default 14 px) and the content.
 */
export function Tile(props: { size: TileSize | WidgetSize; padding?: string; children: ReactNode }) {
  const style: CSSProperties = { ...tileDimensions(props.size), padding: props.padding, position: "relative" };
  return (
    <div className="berth-tile" style={style}>
      {props.children}
    </div>
  );
}
