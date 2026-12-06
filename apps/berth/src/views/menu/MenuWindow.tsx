import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { intents } from "../../lib/ipc";
import { useSnapshot } from "../../lib/useSnapshot";
import { ContextMenu } from "./ContextMenu";

/** Event by which Rust reopens the menu window on another tile; its payload is the tile id. */
export const MENU_EVENT = "berth://menu";

/** One opening of the menu: the tile, and a counter that tells two openings of the same tile apart. */
interface Opening {
  id: number;
  count: number;
}

/**
 * The view of the one reusable menu window. Rust opens it hidden on a tile
 * (the URL's `id` first, then {@link MENU_EVENT}); once it listens for openings
 * and has drawn that tile, the view asks to be shown for that id, so the previous
 * tile never flashes. Rust shows only the latest opening and answers an older id
 * with {@link MENU_EVENT} again (an event can be sent before the view listens).
 * @param props - `id` of the tile of the first opening.
 */
export function MenuWindow({ id }: { id: number }) {
  const snapshot = useSnapshot();
  const [opening, setOpening] = useState<Opening>({ id, count: 0 });
  // Rust may answer `show_menu` with an opening event: it must find the listener in place.
  const [listening, setListening] = useState(false);

  useEffect(() => {
    let live = true;
    const unlisten = listen<unknown>(MENU_EVENT, (event) => {
      const next = event.payload;
      if (typeof next === "number") setOpening((current) => ({ id: next, count: current.count + 1 }));
    });
    void unlisten.then(() => {
      if (live) setListening(true);
    });
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, []);

  const tile = snapshot?.tiles.find((candidate) => candidate.id === opening.id);
  const drawn = tile !== undefined;

  useEffect(() => {
    if (drawn && listening) {
      void intents.showMenu(opening.id).catch((error: unknown) => console.error("show_menu failed", error));
    }
  }, [opening, drawn, listening]);

  if (!snapshot || !tile) return null;
  return <ContextMenu key={opening.count} tile={tile} locked={snapshot.settings.locked} />;
}
