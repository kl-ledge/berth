import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import { intents } from "../../lib/ipc";
import { followProgram } from "../../lib/programData";
import { SETTINGS_SHOWN_EVENT } from "./preview/useWindowShown";

/** The last data of an installed widget's program. */
export interface LiveData {
  /** The widget's id. */
  widget: string;
  /** What its program gave. */
  data: unknown;
}

/** The commands answer in any order: each `external_page` waits for the one before, so that the last one said wins. */
let said: Promise<void> = Promise.resolve();
function sayPage(widget: string | null): Promise<void> {
  said = said.then(() => intents.externalPage(widget)).catch((error: unknown) => console.error("external_page failed", error));
  return said;
}

/**
 * Has the program of the widget whose page is open run, as for a tile, and gives its data. Rust
 * forgets the page when the window is hidden: it is said again each time the window comes back.
 * @param widget - The id of an allowed widget with a program, whose page is open; `undefined` for none.
 * @returns Its last data, or `null` until there is one.
 */
export function usePageProgram(widget: string | undefined): LiveData | null {
  const [live, setLive] = useState<LiveData | null>(null);
  const shown = useRef(true);
  const back = useRef<() => void>(() => undefined);

  useEffect(() => {
    const unlisten = listen<unknown>(SETTINGS_SHOWN_EVENT, ({ payload }) => {
      if (typeof payload !== "boolean") return;
      shown.current = payload;
      if (payload) back.current();
    });
    return () => void unlisten.then((stop) => stop());
  }, []);

  useEffect(() => {
    if (widget === undefined) return;
    const read = async () => {
      // Hidden, the window keeps no program running.
      if (!shown.current) return null;
      await sayPage(widget);
      return intents.externalPageData();
    };
    const followed = followProgram(widget, read, (data) => setLive({ widget, data }));
    back.current = followed.read;
    return () => {
      back.current = () => undefined;
      followed.stop();
      void sayPage(null);
      setLive(null);
    };
  }, [widget]);

  return live;
}
