import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";

/** Event by which Rust says whether the settings window is on screen; its payload is a boolean. */
export const SETTINGS_SHOWN_EVENT = "berth://settings-shown";

/**
 * Whether the settings window is on screen: neither hidden nor minimized, though another window
 * may cover it. Rust says so, since nothing tells WebView2 that the window around it was hidden:
 * `document.visibilityState` may stay « visible ».
 * @returns `true` until Rust says otherwise.
 */
export function useWindowShown(): boolean {
  const [shown, setShown] = useState(true);
  useEffect(() => {
    const unlisten = listen<unknown>(SETTINGS_SHOWN_EVENT, ({ payload }) => {
      if (typeof payload === "boolean") setShown(payload);
    });
    return () => void unlisten.then((stop) => stop());
  }, []);
  return shown;
}
