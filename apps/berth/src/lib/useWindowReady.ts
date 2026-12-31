import { useEffect, useRef } from "react";
import { intents } from "./ipc";

/** The weights of Geist the windows are written in. */
const FONTS = ["400 1em Geist", "500 1em Geist", "600 1em Geist"];

/**
 * Tells Rust, once, that this window can be shown complete: everything it draws has come, it
 * listens to what Rust sends it, and its font is loaded. Rust keeps the window hidden until
 * then, so nothing here waits for an animation frame: a hidden window gets none. The font is
 * asked for by name, since `document.fonts.ready` may settle before a hidden page needs any;
 * one that fails to load does not hold the window back.
 * @param drawn - Whether the page has all it draws; a failed answer counts as one.
 * @param listening - Whether the page's listeners are in place.
 */
export function useWindowReady(drawn: boolean, listening: boolean): void {
  const said = useRef(false);
  const ready = drawn && listening;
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
