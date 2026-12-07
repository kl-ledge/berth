import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useEffect, useState } from "react";

/**
 * Whether Windows' acrylic is behind this window now, as Rust reports it: by `event` on
 * each change, and by `ask` for the current state. A surface is see-through only while it
 * is, so that it never shows the raw desktop behind a window whose acrylic is off.
 * Subscribes before asking, so no change is missed; a report that arrives first wins over
 * the slower reply.
 * @param event - The event Rust sends to this window; its payload is a boolean.
 * @param ask - Asks Rust for the current state; a stable function.
 * @returns `true` while the acrylic is on; `false` until Rust says so.
 * @example
 * const glass = useGlass("search-glass", intents.searchGlass);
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
        (error: unknown) => console.error(`${event}: asking failed`, error),
      ),
    );
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, [event, ask]);
  return glass;
}
