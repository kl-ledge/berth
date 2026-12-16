import { useEffect, useState } from "react";
import { intents, type AppWindowItem } from "../../../lib/ipc";
import { send } from "../send";
import type { ChosenFrame } from "./AppMenu";
import { MenuItem, Popup } from "./Popup";

/** Width of the window menu. */
const WIDTH = 260;

/**
 * The « Fenêtre » menu: one row per window of the active application, the one in front
 * marked with a coral dot; choosing a row brings that window forward. The list is
 * asked for each time the menu opens, since its ids last only until the next list;
 * `onReady` says when it has arrived, and the menu has its final size.
 * @param props - How the menu closes and moves; see {@link ChosenFrame}.
 * @returns The window menu.
 */
export function WindowMenu({ onChosen, onReady, ...frame }: ChosenFrame & { onReady?: () => void }) {
  const [windows, setWindows] = useState<AppWindowItem[] | null>(null);
  const listed = windows !== null;
  useEffect(() => {
    if (listed) onReady?.();
  }, [listed, onReady]);

  useEffect(() => {
    let live = true;
    intents.appWindows().then(
      (list) => {
        if (live) setWindows(list);
      },
      (error: unknown) => {
        console.error("app_windows failed", error);
        if (live) setWindows([]);
      },
    );
    return () => {
      live = false;
    };
  }, []);

  // Rust closes the panel and gives the chosen window the foreground, in one step.
  const activate = (id: number) => () => {
    onChosen();
    send("app_activate", intents.appActivate(id));
  };

  return (
    <Popup {...frame} label="Fenêtre" width={WIDTH}>
      {windows?.length === 0 ? <MenuItem label="Aucune fenêtre" disabled onSelect={() => undefined} /> : null}
      {windows?.map((window) => (
        <button
          key={window.id}
          type="button"
          className="berth-mi"
          role="menuitemradio"
          aria-checked={window.current}
          tabIndex={-1}
          onClick={activate(window.id)}
        >
          <span className="berth-ellipsis">{window.title}</span>
          <span className="berth-mi-dot" aria-hidden="true" data-current={window.current} />
        </button>
      ))}
    </Popup>
  );
}
