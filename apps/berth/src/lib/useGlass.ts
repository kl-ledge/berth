import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useEffect, useState } from "react";

/**
 * What Rust says of Windows' acrylic behind this window: by `event` on each change, and by
 * `ask` for the current state. For a window that waits for the answer before it shows; the
 * others use {@link useGlass}. Subscribes before asking, so no change is missed; a report that arrives first wins over
 * the slower reply.
 * @param event - The event Rust sends to this window; its payload is a boolean.
 * @param ask - Asks Rust for the current state; a stable function.
 * @returns Whether the acrylic is on; `null` until Rust answers. A question that fails is answered `false`.
 */
export function useGlassAnswer(event: string, ask: () => Promise<boolean>): boolean | null {
  const [glass, setGlass] = useState<boolean | null>(null);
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
        (error: unknown) => {
          console.error(`${event}: asking failed`, error);
          if (live && !fresh) setGlass(false);
        },
      ),
    );
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, [event, ask]);
  return glass;
}

/**
 * Whether Windows' acrylic is behind this window now. A surface is see-through only while it
 * is, so that it never shows the raw desktop behind a window whose acrylic is off.
 * @param event - The event Rust sends to this window; its payload is a boolean.
 * @param ask - Asks Rust for the current state; a stable function.
 * @returns `true` while the acrylic is on; `false` until Rust says so.
 * @example
 * const glass = useGlass("search-glass", intents.searchGlass);
 */
export function useGlass(event: string, ask: () => Promise<boolean>): boolean {
  return useGlassAnswer(event, ask) === true;
}
