import type { DockItemView, DockView } from "../../lib/snapshot";

/**
 * The slots of one screen's dock: its own list when it shows only its screen's open apps,
 * every open app otherwise.
 * @param dock - The docks, from the snapshot.
 * @param monitor - The stable id of the dock's monitor, or `null` when it is not known.
 * @returns The slots, left to right; the same array for the same snapshot.
 */
export function dockItems(dock: DockView, monitor: string | null): DockItemView[] {
  return dock.screens.find((screen) => screen.monitor === monitor)?.items ?? dock.items;
}
