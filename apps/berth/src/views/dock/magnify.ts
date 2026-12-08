/** How much the icon right under the pointer grows: 32 px becomes 52 px. */
const GROWTH = 0.62;
/** How many ranks away from the pointer an icon still grows. */
const REACH = 2.6;

/**
 * Icon size in logical px for item `index`, the pointer at `pointer` (in items), or the base size.
 * The curve is the mockup's: `round(base × (1 + 0.62 × sin(f × π/2)))`, with
 * `f = max(0, 1 − d / 2.6)` and `d = |index + 0.5 − pointer|`. An icon out of reach keeps
 * the base size unrounded, so a fractional base (85 % is 27.2 px) does not shift far icons.
 * @param index - The item's rank in the dock, separators counted.
 * @param pointer - The pointer's position in ranks from the shell's left edge, `null` outside.
 * @param base - The icon size at rest.
 * @param magnify - Whether the user turned the magnifier on.
 * @returns The icon's width and height.
 * @example
 * magnifiedSize(2, 2.5, 32, true); // 52: the pointer is on item 2's centre
 */
export function magnifiedSize(index: number, pointer: number | null, base: number, magnify: boolean): number {
  if (pointer === null || !magnify) return base;
  const f = Math.max(0, 1 - Math.abs(index + 0.5 - pointer) / REACH);
  return f === 0 ? base : Math.round(base * (1 + GROWTH * Math.sin((f * Math.PI) / 2)));
}

/** A slot's horizontal extent in the dock view, in logical px. */
export interface SlotBox {
  /** Left edge. */
  left: number;
  /** Right edge. */
  right: number;
}

/**
 * The pointer's position in ranks, from where the slots stand now: `i + t` over slot `i`,
 * `t` the fraction of its width left of the pointer; the boundary `i + 1` in the gap after
 * it; 0 or the slot count off the ends. Split evenly over the shell instead, the padding,
 * the narrow separator and the magnified icons shift the rank, and at the ends a
 * neighbour outgrows the icon under the pointer.
 * @param x - The pointer's x, in the slots' coordinates.
 * @param slots - The slots in order, separators counted.
 * @returns The rank, or `null` without a slot.
 * @example
 * ```ts
 * pointerRank(50, [{ left: 16, right: 48 }, { left: 60, right: 92 }]); // 1: in the gap
 * ```
 */
export function pointerRank(x: number, slots: readonly SlotBox[]): number | null {
  if (slots.length === 0) return null;
  for (const [index, { left, right }] of slots.entries()) {
    if (x < left) return index;
    if (x < right) return index + (x - left) / (right - left);
  }
  return slots.length;
}
