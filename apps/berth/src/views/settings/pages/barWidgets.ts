/**
 * The order of the bar's widgets, as the Top bar page edits it. Pure: each function
 * returns the new `barWidgets` list to send, the page sends it.
 * @packageDocumentation
 */

/**
 * The rows of the page: the chosen widgets first, in bar order, then the others in
 * registry order. A chosen kind the page does not offer is left out of the rows.
 * @param chosen - The settings' `barWidgets`.
 * @param offered - The kinds that have a bar view, in registry order.
 * @returns The kinds, one per row.
 */
export function rowsOf(chosen: readonly string[], offered: readonly string[]): string[] {
  const shown = chosen.filter((kind) => offered.includes(kind));
  return [...shown, ...offered.filter((kind) => !shown.includes(kind))];
}

/**
 * The list with `kind` added at the end of the bar, or taken out of it.
 * @param chosen - The settings' `barWidgets`.
 * @param kind - The widget switched.
 * @param on - Whether it goes in the bar.
 * @returns The new list.
 */
export function toggled(chosen: readonly string[], kind: string, on: boolean): string[] {
  const without = chosen.filter((k) => k !== kind);
  return on ? [...without, kind] : without;
}

/**
 * The list with `kind` swapped with its neighbour, one place to the left (`-1`) or to
 * the right (`1`); unchanged at either end or when `kind` is not in the bar.
 * @param chosen - The settings' `barWidgets`.
 * @param kind - The widget moved.
 * @param step - `-1` or `1`.
 * @returns The new list.
 */
export function moved(chosen: readonly string[], kind: string, step: -1 | 1): string[] {
  const list = [...chosen];
  const from = list.indexOf(kind);
  const to = from + step;
  if (from < 0 || to < 0 || to >= list.length) return list;
  [list[from], list[to]] = [list[to] as string, list[from] as string];
  return list;
}
