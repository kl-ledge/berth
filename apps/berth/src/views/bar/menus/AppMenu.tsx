import { useEffect, useState } from "react";
import { intents, type AppAction } from "../../../lib/ipc";
import { send } from "../send";
import { MenuItem, MenuRule, Popup, type MenuFrame } from "./Popup";

/** A menu whose choices Rust carries out after closing the panel itself. */
export interface ChosenFrame extends MenuFrame {
  /** Takes the menu off the screen once a choice is sent; Rust closes the panel. */
  onChosen: () => void;
}

/** Width of the application menu, from the mockup. */
const WIDTH = 230;

/**
 * Sends `action` for the window in front. Rust closes the panel first, giving that window
 * the foreground back, then runs the action: in that order a minimized window stays
 * minimized and the keystroke actions (F11, F1) reach it.
 * @param action - The action to perform.
 * @param onChosen - Takes the menu off the screen.
 * @returns The item's handler.
 */
export function appActionFromMenu(action: AppAction, onChosen: () => void): () => void {
  return () => {
    onChosen();
    send("app_action", intents.appAction(action));
  };
}

/**
 * The menu of the active application's name: window commands for the window in front.
 * « Agrandir » reads « Restaurer » while that window is maximized.
 * @param props - The application's name, for the menu's label, and how the menu closes and moves;
 * see {@link ChosenFrame}.
 * @returns The application menu.
 */
export function AppMenu({ name, onChosen, ...frame }: ChosenFrame & { name: string }) {
  const act = (action: AppAction) => appActionFromMenu(action, onChosen);
  // Asked each time the menu opens: a window is maximized or restored without the bar knowing.
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    let live = true;
    intents.appMaximized().then(
      (on) => {
        if (live) setMaximized(on);
      },
      (error: unknown) => console.error("app_maximized failed", error),
    );
    return () => {
      live = false;
    };
  }, []);
  return (
    <Popup {...frame} label={name} width={WIDTH}>
      <MenuItem label="Réduire" onSelect={act("minimize")} />
      <MenuItem label={maximized ? "Restaurer" : "Agrandir"} onSelect={act("toggleMaximize")} />
      <MenuItem label="Plein écran" shortcut="F11" keys="F11" onSelect={act("fullscreen")} />
      <MenuItem label="Ancrer à gauche" shortcut="Ctrl Alt ←" keys="Control+Alt+ArrowLeft" onSelect={act("snapLeft")} />
      <MenuItem label="Ancrer à droite" shortcut="Ctrl Alt →" keys="Control+Alt+ArrowRight" onSelect={act("snapRight")} />
      <MenuRule />
      <MenuItem label="Fermer la fenêtre" shortcut="Alt F4" keys="Alt+F4" onSelect={act("close")} />
      <MenuItem label="Quitter l'application" onSelect={act("quitApp")} />
    </Popup>
  );
}
