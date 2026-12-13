import type { CSSProperties, ReactNode } from "react";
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
export function tileDimensions(size: WidgetSize): { width: number; height: number } {
  const wide = size !== "small";
  const tall = size === "large";
  return {
    width: wide ? 2 * CELL_W + GUTTER : CELL_W,
    height: tall ? 2 * CELL_H + GUTTER : CELL_H,
  };
}

/**
 * The card every widget is drawn on: size, radius, surface and padding.
 * Its look (colour, border, shadow) comes from the `berth-tile` class.
 * @param props - The tile size, an optional CSS padding (default 14 px) and the content.
 */
export function Tile(props: { size: WidgetSize; padding?: string; children: ReactNode }) {
  const style: CSSProperties = { ...tileDimensions(props.size), padding: props.padding, position: "relative" };
  return (
    <div className="berth-tile" style={style}>
      {props.children}
    </div>
  );
}
