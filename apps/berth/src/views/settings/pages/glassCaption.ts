import type { BareParts } from "../../../lib/snapshot";

const NAMES: readonly (readonly [keyof BareParts, string])[] = [
  ["topbar", "la barre du haut"],
  ["widgets", "les widgets"],
  ["dock", "le dock"],
];

/**
 * The line under the « Transparence » slider: what it still drives, the bare parts left out.
 * @param bare - The parts with no background (« Sans fond »).
 * @returns The French caption.
 */
export function glassCaption(bare: BareParts): string {
  const rest = NAMES.filter(([part]) => !bare[part]).map(([, name]) => name);
  const applies =
    rest.length === NAMES.length
      ? "S'applique à toutes les fenêtres de Berth."
      : `Règle ${[...rest, "les menus"].join(", ")} et les fenêtres de Berth.`;
  return `0 : opaque. 100 : translucide. ${applies}`;
}
