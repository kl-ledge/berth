import { manifestFor } from "@berth/widgets";
import type { WidgetKind, WidgetSize } from "../../lib/snapshot";

/** Said on a choice that needs a free cell the tile's screen does not have (as in the gallery). */
export const NO_ROOM = "Pas de place sur cet écran";

/** Sizes from smallest to largest, the order every size choice reads in. */
const ORDER: readonly WidgetSize[] = ["small", "wide", "large"];

/**
 * The sizes a tile of `kind` may take, from smallest to largest: those its widget declares.
 * @param kind - The tile's widget kind.
 * @param current - The tile's size, the only one offered when `kind` is unknown.
 * @returns The sizes to offer, in `small, wide, large` order.
 */
export function offeredSizes(kind: WidgetKind, current: WidgetSize): WidgetSize[] {
  const declared = manifestFor(kind)?.sizes;
  if (!declared) return [current];
  return ORDER.filter((size) => declared.includes(size));
}
