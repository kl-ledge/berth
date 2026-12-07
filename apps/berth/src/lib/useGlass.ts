import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useEffect, useState } from "react";

/**
 * Whether Windows' acrylic stands behind this window's glass surface now, as Rust reports
 * it: on each change through `event`, and once through `ask`. A surface is see-through
 * only while it is, since Rust records the acrylic only once DWM accepted it. Subscribes
 * before asking, so no change is missed; a report that arrives first wins over the slower
 * reply.
 * @param event - The window event Rust sends at each change, with a boolean payload.
 * @param ask - The command that answers the current state.
 * @returns `true` while the acrylic is on; `false` until Rust says so.
 * @example
 * const glass = useGlass("dock-glass", intents.dockGlass);
 */
export function useGlass(event: string, ask: () => Promise<boolean>): boolean {
  const [glass, setGlass] = useState(false);
  useEffect(() => {
    let live = true;
    let fresh = false;
    const unlisten = getCurrentWebviewWindow().listen<boolean>(event, (report) => {
      if (!live) return;
      fresh = true;
      setGlass(report.payload === true);
    });
    void unlisten.then(() =>
      ask().then(
        (on) => {
          if (live && !fresh) setGlass(on === true);
        },
        (error: unknown) => console.error(`${event} failed`, error),
      ),
    );
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, [event, ask]);
  return glass;
}
