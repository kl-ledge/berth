import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import { intents } from "../../lib/ipc";
import { followLive, followProgram } from "../../lib/programData";
import type { ExternalLive } from "../../lib/snapshot";
import { SETTINGS_SHOWN_EVENT } from "./preview/useWindowShown";

/** The last data of an installed widget's program. */
export interface LiveData {
  /** The widget's id. */
  widget: string;
  /** What its program gave. */
  data: unknown;
}

/** What the program of the widget whose page is open gives. */
export interface PageProgram {
  /** Its last data, for the preview, or `null` until there is one. */
  data: LiveData | null;
  /** Its lists and lines, for the settings, or `null` until they are read. */
  live: ExternalLive | null;
}

/** The commands answer in any order: each `external_page` waits for the one before, so that the last one said wins. */
let said: Promise<void> = Promise.resolve();
function sayPage(widget: string | null): Promise<void> {
  said = said.then(() => intents.externalPage(widget)).catch((error: unknown) => console.error("external_page failed", error));
  return said;
}

/**
 * Has the program of the widget whose page is open run, as for a tile, and gives its data, its lists and its lines. Rust
 * forgets the page when the window is hidden: it is said again each time the window comes back.
 * @param widget - The id of an allowed widget with a program, whose page is open; `undefined` for none.
 * @param revision - The revision of its files: the data of others is dropped, without leaving the page.
 * @returns What it gave.
 */
export function usePageProgram(widget: string | undefined, revision = 0): PageProgram {
  const [data, setData] = useState<(LiveData & { revision: number }) | null>(null);
  const [live, setLive] = useState<{ widget: string; given: ExternalLive } | null>(null);
  const shown = useRef(true);
  const back = useRef<() => void>(() => undefined);
  /** Says the page once each time it comes on screen, before anything is read: Rust sends nothing earlier. */
  const arrive = useRef<() => Promise<void>>(() => Promise.resolve());
  const readData = useRef<() => void>(() => undefined);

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
    let visit: Promise<void> | undefined;
    arrive.current = () => (visit ??= sayPage(widget));
    const readLive = async () => {
      // Hidden, the window keeps no program running.
      if (!shown.current) return null;
      await arrive.current();
      return intents.externalLive(widget);
    };
    const followedLive = followLive(widget, readLive, (given) => setLive({ widget, given }));
    back.current = () => {
      visit = undefined;
      readData.current();
      followedLive.read();
    };
    return () => {
      back.current = () => undefined;
      followedLive.stop();
      void sayPage(null);
      setLive(null);
    };
  }, [widget]);

  // After the page's own effect, which says the page.
  useEffect(() => {
    if (widget === undefined) return;
    const read = async () => {
      if (!shown.current) return null;
      await arrive.current();
      return intents.externalPageData();
    };
    const followed = followProgram(widget, revision, read, (data) => setData({ widget, revision, data }));
    readData.current = followed.read;
    return () => {
      readData.current = () => undefined;
      followed.stop();
      setData(null);
    };
  }, [widget, revision]);

  const current = data !== null && data.widget === widget && data.revision === revision;
  return { data: current ? data : null, live: live?.widget === widget ? (live?.given ?? null) : null };
}
