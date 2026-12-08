import type { DockItemView } from "../../lib/snapshot";

/** Which separator row a dock app shows. */
export type SeparatorAction = "add" | "remove";

/**
 * The separator row of a dock app: adding one after the last pinned app does
 * nothing, because a trailing separator is dropped, so that row stays hidden.
 * An existing separator can still be removed.
 * @param pinned - Whether the app is pinned. An unpinned app has no separator row.
 * @param separatorAfter - Whether a user separator already follows it.
 * @param pinnedFollows - Whether another pinned app comes after it.
 * @returns `"add"`, `"remove"`, or `null` when the row is hidden.
 * @example
 * separatorAction(true, false, false); // null: nothing pinned follows
 */
export function separatorAction(pinned: boolean, separatorAfter: boolean, pinnedFollows: boolean): SeparatorAction | null {
  if (!pinned) return null;
  if (separatorAfter) return "remove";
  return pinnedFollows ? "add" : null;
}

/**
 * Whether a pinned app comes after `key` in the dock.
 * @param items - The dock's slots, in order.
 * @param key - The app looked at.
 * @returns `true` when a later slot is a pinned app.
 * @example
 * pinnedAppFollows(items, "explorer"); // true when Notepad is pinned after it
 */
export function pinnedAppFollows(items: DockItemView[], key: string): boolean {
  const at = items.findIndex((item) => item.kind === "app" && item.key === key);
  return at >= 0 && items.slice(at + 1).some((item) => item.kind === "app" && item.pinned);
}
