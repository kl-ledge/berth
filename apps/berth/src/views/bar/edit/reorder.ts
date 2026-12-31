/**
 * Pure arithmetic behind the bar's edit mode: where the chips lie, where a dragged one would
 * drop, and the FLIP offsets of the others. Everything is in viewport px, as
 * `getBoundingClientRect` and `clientX` give them. The caller sends one `set_bar_widgets` on
 * release, and none when the order did not change (see {@link sameOrder}).
 */

/** One chip's horizontal place. */
export interface Slot {
  kind: string;
  left: number;
  width: number;
}

/** The chips laid side by side from `start`, `gap` apart; a kind without a width is skipped. */
export function slots(order: readonly string[], widths: Readonly<Record<string, number>>, start: number, gap: number): Slot[] {
  const out: Slot[] = [];
  let left = start;
  for (const kind of order) {
    const width = widths[kind];
    if (width === undefined) continue;
    out.push({ kind, left, width });
    left += width + gap;
  }
  return out;
}

/**
 * The bar's list once its chips are in the order `next`. A widget without a chip (uninstalled, in
 * error, or unknown to this build) keeps its place for its return.
 * @param chosen - The settings' `barWidgets`.
 * @param next - The chips' kinds, in their new order.
 * @returns The new list.
 */
export function keepPlaces(chosen: readonly string[], next: readonly string[]): string[] {
  let at = 0;
  return chosen.map((kind) => (next.includes(kind) ? (next[at++] ?? kind) : kind));
}

/** The first index whose slot centre is strictly greater than `centre`, else `others.length`. */
export function dropIndex(others: readonly Slot[], centre: number): number {
  const index = others.findIndex((slot) => slot.left + slot.width / 2 > centre);
  return index === -1 ? others.length : index;
}

/** `kind` taken out and put back at `index` among the others; an unchanged copy when absent. */
export function reordered(order: readonly string[], kind: string, index: number): string[] {
  if (!order.includes(kind)) return [...order];
  const others = order.filter((k) => k !== kind);
  others.splice(index, 0, kind);
  return others;
}

/**
 * One pointer step: the order the drag previews when the dragged chip's left edge is `left`,
 * judged against the other chips' centres in the current preview layout. A chip held
 * against an edge of `zone` ({@link clampLeft}) drops at that end: a chip wider than the
 * last (or first) one could otherwise never bring its centre past that chip's.
 */
export function previewOrder(
  order: readonly string[],
  widths: Readonly<Record<string, number>>,
  start: number,
  gap: number,
  kind: string,
  left: number,
  zone?: { left: number; right: number },
): string[] {
  const width = widths[kind] ?? 0;
  const others = slots(order, widths, start, gap).filter((slot) => slot.kind !== kind);
  if (zone && left >= zone.right - width) return reordered(order, kind, others.length);
  if (zone && left <= zone.left) return reordered(order, kind, 0);
  return reordered(order, kind, dropIndex(others, left + width / 2));
}

/** `left` held so a chip of `width` stays inside `zone`. */
export function clampLeft(left: number, width: number, zone: { left: number; right: number }): number {
  return Math.min(Math.max(left, zone.left), zone.right - width);
}

/** The FLIP offsets `before[k] - after[k]` of the kinds in both whose left moved. */
export function shifts(before: Readonly<Record<string, number>>, after: Readonly<Record<string, number>>): Record<string, number> {
  const out: Record<string, number> = {};
  for (const [kind, was] of Object.entries(before)) {
    const now = after[kind];
    if (now !== undefined && now !== was) out[kind] = was - now;
  }
  return out;
}

/** Leaving kinds absent from `order` put back at their former index (clamped), once each. */
export function withLeaving(order: readonly string[], leaving: readonly { kind: string; index: number }[]): string[] {
  const out = [...order];
  for (const { kind, index } of leaving) {
    if (out.includes(kind)) continue;
    out.splice(Math.min(index, out.length), 0, kind);
  }
  return out;
}

/** Whether two orders list the same kinds in the same sequence. */
export function sameOrder(a: readonly string[], b: readonly string[]): boolean {
  return a.length === b.length && a.every((kind, i) => kind === b[i]);
}
