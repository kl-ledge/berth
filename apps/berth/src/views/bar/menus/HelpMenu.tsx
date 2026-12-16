import { appActionFromMenu, type ChosenFrame } from "./AppMenu";
import { MenuItem, Popup } from "./Popup";

/** Width of the help menu. */
const WIDTH = 230;

/**
 * The « Aide » menu: one item that asks the active application for its help (F1).
 * @param props - The application's name and how the menu closes and moves; see {@link ChosenFrame}.
 * @returns The help menu.
 */
export function HelpMenu({ name, onChosen, ...frame }: ChosenFrame & { name: string }) {
  return (
    <Popup {...frame} label="Aide" width={WIDTH}>
      <MenuItem label={`Aide de ${name}`} onSelect={appActionFromMenu("help", onChosen)} />
    </Popup>
  );
}
