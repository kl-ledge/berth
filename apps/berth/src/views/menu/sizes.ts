import { manifestIn } from "../../lib/manifests";
import type { Snapshot, TileView, WidgetSize } from "../../lib/snapshot";

/** Said on a choice that needs a free cell the tile's screen does not have (as in the gallery). */
export const NO_ROOM = "Pas de place sur cet écran";

/** Sizes from smallest to largest, the order every size choice reads in. */
const ORDER: readonly WidgetSize[] = ["small", "wide", "large"];

/**
 * The sizes a tile may take, from smallest to largest: those its widget declares.
 * @param snapshot - The state, which lists the installed widgets.
 * @param tile - The tile; its own size is the only one offered when its kind is unknown.
 * @returns The sizes to offer, in `small, wide, large` order.
 */
export function offeredSizes(snapshot: Snapshot, tile: TileView): WidgetSize[] {
  const declared = manifestIn(snapshot, tile.kind)?.sizes;
  if (!declared) return [tile.size];
  return ORDER.filter((size) => declared.includes(size));
}
