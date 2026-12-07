import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useEffect, useState } from "react";
import { intents } from "../../lib/ipc";

/** Sent by Rust to a bar window each time its acrylic goes on or off; the payload is a boolean. */
export const BAR_GLASS_EVENT = "bar-glass";

/**
 * Whether Windows' acrylic is behind this bar window now, as Rust reports it. The strip
 * is see-through only while it is: before an open panel's window folds and the acrylic
 * is back, a see-through strip would show the raw desktop. Subscribes before asking, so
 * no change is missed; a report that arrives first wins over the slower reply.
 * @returns `true` while the acrylic is on; `false` until Rust says so.
 */
export function useBarGlass(): boolean {
  const [glass, setGlass] = useState(false);
  useEffect(() => {
    let live = true;
    let fresh = false;
    const unlisten = getCurrentWebviewWindow().listen<boolean>(BAR_GLASS_EVENT, (event) => {
      if (!live) return;
      fresh = true;
      setGlass(event.payload === true);
    });
    void unlisten.then(() =>
      intents.barGlass().then(
        (on) => {
          if (live && !fresh) setGlass(on === true);
        },
        (error: unknown) => console.error("bar_glass failed", error),
      ),
    );
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, []);
  return glass;
}
