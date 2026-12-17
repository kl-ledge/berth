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
