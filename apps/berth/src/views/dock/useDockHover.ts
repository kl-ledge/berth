import { useEffect, useRef, type PointerEvent } from "react";
import { intents } from "../../lib/ipc";
import type { AppKey } from "../../lib/snapshot";
import { send } from "../bar/send";
import { nextStamp } from "./stamp";

/** The pointer handlers that report the hovered app; they go on the dock's shell. */
export interface DockHoverHandlers {
  /** Reports the app under the pointer when it is not the one already reported. */
  onPointerMove: (event: PointerEvent<HTMLElement>) => void;
  /** Reports that the pointer left the dock. */
  onPointerLeave: () => void;
}

/**
 * Tells Rust which app the pointer rests on, so that it can open the app's window
 * previews. The app is sent when it changes, from one app to the next with nothing
 * between; `null` is sent when the pointer goes onto a separator, the shell's gap or off
 * the dock, but only after an app was sent. A press makes Rust forget the app, and the
 * same app is not sent again until the pointer has left it, so a click does not bring the
 * panel back. A drag sends nothing, and forgets the app at its end. Each message is stamped
 * ({@link nextStamp}) in one count with the presses' dismissals, so that Rust can drop one
 * that arrives late.
 * @param dragging - Whether an app is being dragged, button held.
 * @returns The shell's handlers.
 */
export function useDockHover(dragging: boolean): DockHoverHandlers {
  const last = useRef<AppKey | null>(null);
  useEffect(() => {
    if (!dragging) last.current = null;
  }, [dragging]);

  const report = (key: AppKey | null, center: number) => {
    if (last.current === key) return;
    last.current = key;
    send("dock_hover", intents.dockHover(key === null ? null : { key, center }, nextStamp()));
  };

  return {
    onPointerMove: (event) => {
      if (dragging) return;
      const button = (event.target as Element).closest<HTMLElement>("button.dk");
      const rect = button?.getBoundingClientRect();
      report(button?.dataset.slot ?? null, rect ? rect.left + rect.width / 2 : 0);
    },
    onPointerLeave: () => {
      if (!dragging) report(null, 0);
    },
  };
}
