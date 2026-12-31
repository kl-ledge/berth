import { externalIn } from "../../../../lib/manifests";
import type { Snapshot, TileView } from "../../../../lib/snapshot";
import { externalId } from "../../jump";

/**
 * The tiles that show a widget. Those of one of Berth's kinds are never a folder's of the same name.
 * @param snapshot - The state.
 * @param widget - The name of the widget's page (see `externalPage`).
 * @returns Its tiles, in the snapshot's order.
 */
export function tilesOf(snapshot: Snapshot, widget: string): TileView[] {
  const id = externalId(widget);
  if (id !== undefined && !externalIn(snapshot, id)) return [];
  return snapshot.tiles.filter((tile) => tile.kind === (id ?? widget));
}
