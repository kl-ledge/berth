import type { WidgetSize } from "./snapshot";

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
