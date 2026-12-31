import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import { intents } from "./ipc";

/** Event by which Rust says this window is on screen, still unseen by the user: it may paint. Its payload numbers this painting. */
export const WINDOW_SHOWN_EVENT = "berth://window-shown";

/** The weights of Geist the windows are written in. */
const FONTS = ["400 1em Geist", "500 1em Geist", "600 1em Geist"];

/**
 * Tells Rust, once, that this window can be shown complete: everything it draws has come, it
 * listens to what Rust sends it, and its font is loaded. Rust keeps the window hidden until
 * then, so nothing here waits for an animation frame: a hidden window gets none. The font is
 * asked for by name, since `document.fonts.ready` may settle before a hidden page needs any;
 * one that fails to load does not hold the window back.
 *
 * Rust then shows the window without the user seeing it and says so ({@link WINDOW_SHOWN_EVENT}):
 * the second animation frame after that means the first one was drawn, and the hook tells Rust.
 * @param drawn - Whether the page has all it draws; a failed answer counts as one.
 * @param listening - Whether the page's listeners are in place.
 */
export function useWindowReady(drawn: boolean, listening: boolean): void {
  const said = useRef(false);
  const [hearing, setHearing] = useState(false);
  useEffect(() => {
    const unlisten = listen<number>(WINDOW_SHOWN_EVENT, ({ payload: turn }) => {
      requestAnimationFrame(() =>
        requestAnimationFrame(() => {
          intents.windowPainted(turn).catch((error: unknown) => console.error("window-ready: telling it is painted failed", error));
        }),
      );
    });
    unlisten.then(
      () => setHearing(true),
      (error: unknown) => {
        console.error("window-ready: listening failed", error);
        // Rust shows the window without the answer after its own delay.
        setHearing(true);
      },
    );
    return () =>
      void unlisten.then(
        (stop) => stop(),
        () => undefined,
      );
  }, []);
  const ready = drawn && listening && hearing;
  useEffect(() => {
    if (!ready || said.current) return;
    let live = true;
    void Promise.allSettled(FONTS.map((font) => document.fonts.load(font))).then((fonts) => {
      if (!live) return;
      for (const font of fonts) if (font.status === "rejected") console.error("window-ready: a font did not load", font.reason);
      said.current = true;
      // Reading a size has the page laid out now, with the font, before the window shows.
      document.body.getBoundingClientRect();
      intents.windowReady().catch((error: unknown) => console.error("window-ready: telling failed", error));
    });
    return () => {
      live = false;
    };
  }, [ready]);
}
