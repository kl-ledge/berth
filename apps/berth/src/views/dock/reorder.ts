import type { AppKey, DockItemView } from "../../lib/snapshot";

/** The shell's padding before the first slot, in logical px (dock.css). */
const PAD = 16;
/** A separator's width, in logical px (dock.css). */
const SEPARATOR = 9;

/** The dock at rest: what places its slots, the magnifier left out. */
export interface Rest {
  /** Icon size at rest, in logical px. */
  base: number;
  /** Gap between slots, in logical px. */
  gap: number;
}

/** Where a drag puts things. */
export interface DragLayout {
  /**
   * Where the dragged app would land, as `dock_move` takes it: its rank among the pinned
   * apps once it is taken out; `null` when a running app is still among the running ones.
   */
  slot: number | null;
  /** How far each slot of the dock is moved sideways, in logical px, by item index. */
  offsets: number[];
}

/** Slots that move together: an app with its user separator, or the automatic separator. */
interface Unit {
  /** The app's key; `null` for the automatic separator. */
  key: AppKey | null;
  pinned: boolean;
  /** Item indices, left to right. */
  items: number[];
  width: number;
}

/** Groups the dock's items into units: a user separator goes with the app before it. */
function unitsOf(items: DockItemView[], { base, gap }: Rest): Unit[] {
  const units: Unit[] = [];
  items.forEach((item, index) => {
    const last = units.at(-1);
    if (item.kind === "separator" && item.after !== null && last?.key === item.after) {
      last.items.push(index);
      last.width += gap + SEPARATOR;
    } else if (item.kind === "separator") {
      units.push({ key: null, pinned: false, items: [index], width: SEPARATOR });
    } else {
      units.push({ key: item.key, pinned: item.pinned, items: [index], width: base });
    }
  });
  return units;
}

/** The left edge of each unit laid out in order, from the shell's left edge. */
function lefts(units: Unit[], gap: number): Map<Unit, number> {
  const at = new Map<Unit, number>();
  let x = PAD;
  for (const unit of units) {
    at.set(unit, x);
    x += unit.width + gap;
  }
  return at;
}

/**
 * Lays out the dock while app `key` is dragged with the pointer at `x`, in logical px from
 * the shell's left edge. The slot counts the other pinned apps whose centre at rest is left
 * of the pointer, so it opens before or after a neighbour as the pointer passes its middle;
 * a running app stays among the running ones until the pointer passes the automatic
 * separator. The neighbours move aside to where the drop would put them; the dragged app
 * and its user separator follow the pointer, centred under it.
 * @param items - The dock's slots, as the snapshot gives them.
 * @param rest - The dock's sizes at rest.
 * @param key - The dragged app.
 * @param x - The pointer, in logical px from the shell's left edge.
 * @returns The slot and the offsets; no slot and no offsets if `key` is not in the dock.
 * @example
 * ```ts
 * // Explorer (with a separator), Notepad: Notepad dragged left of Explorer's centre.
 * dragLayout(items, { base: 32, gap: 12 }, notepad, 25).slot; // 0
 * ```
 */
export function dragLayout(items: DockItemView[], rest: Rest, key: AppKey, x: number): DragLayout {
  const offsets = items.map(() => 0);
  const units = unitsOf(items, rest);
  const dragged = units.find((unit) => unit.key === key);
  if (!dragged) return { slot: null, offsets };
  const before = lefts(units, rest.gap);
  const others = units.filter((unit) => unit !== dragged);
  const pinned = others.filter((unit) => unit.pinned);
  const auto = units.find((unit) => unit.key === null);
  const autoEnd = auto ? (before.get(auto) ?? 0) + auto.width : Infinity;

  const slot =
    !dragged.pinned && x > autoEnd
      ? null
      : pinned.filter((unit) => (before.get(unit) ?? 0) + rest.base / 2 < x).length;
  if (slot !== null) {
    const next = pinned[slot];
    const last = pinned.at(-1);
    // After the last pinned app means before the automatic separator.
    const at = next ? others.indexOf(next) : last ? others.indexOf(last) + 1 : 0;
    const after = lefts([...others.slice(0, at), dragged, ...others.slice(at)], rest.gap);
    for (const unit of others) {
      const by = (after.get(unit) ?? 0) - (before.get(unit) ?? 0);
      for (const index of unit.items) offsets[index] = by;
    }
  }
  const follow = x - ((before.get(dragged) ?? 0) + rest.base / 2);
  for (const index of dragged.items) offsets[index] = follow;
  return { slot, offsets };
}

/**
 * Where moving app `key` one rank sideways puts it, as `dock_move` takes it: a pinned app
 * swaps with its pinned neighbour; a running app moved left is pinned last.
 * @param items - The dock's slots.
 * @param key - The app to move.
 * @param by - -1 for left, 1 for right.
 * @returns The rank to send, or `null` when the app has nowhere to go that way.
 * @example
 * rankMove(items, secondPinned, -1); // 0
 */
export function rankMove(items: DockItemView[], key: AppKey, by: -1 | 1): number | null {
  const pinned = items.flatMap((item) => (item.kind === "app" && item.pinned ? [item.key] : []));
  const at = pinned.indexOf(key);
  if (at < 0) return by < 0 && items.some((item) => item.kind === "app" && item.key === key) ? pinned.length : null;
  const to = at + by;
  return to >= 0 && to < pinned.length ? to : null;
}
