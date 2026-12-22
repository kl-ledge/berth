import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";
import { send } from "./pages/send";

/**
 * Whether this window is maximized, read when it opens and again at each resize: it is also
 * maximized and restored by a double click on the title bar and by Berth's placement keys.
 * @returns True while maximized.
 */
export function useMaximized(): boolean {
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    const window = getCurrentWindow();
    let live = true;
    const read = () =>
      send(
        "is_maximized",
        window.isMaximized().then((now) => {
          if (live) setMaximized(now);
        }),
      );
    read();
    const unlisten = window.onResized(read);
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, []);
  return maximized;
}
