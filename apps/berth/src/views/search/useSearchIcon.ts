import { useEffect, useState } from "react";
import { intents } from "../../lib/ipc";

// One request per icon id for the life of the window: an application's icon does not
// change between two queries, and the window lives as long as Berth.
const asked = new Map<string, Promise<string | null>>();

function iconFor(id: string): Promise<string | null> {
  let icon = asked.get(id);
  if (!icon) {
    icon = intents.searchIcon(id).catch((error: unknown) => {
      console.error("search_icon failed", error);
      return null;
    });
    asked.set(id, icon);
  }
  return icon;
}

/**
 * The icon of a search result, asked from Rust once per id.
 * @param id - The result's icon id, or `null` when it has none.
 * @returns The icon as a data URL, or `null` while it loads or when there is none.
 */
export function useSearchIcon(id: string | null): string | null {
  const [icon, setIcon] = useState<{ id: string; src: string | null } | null>(null);
  useEffect(() => {
    if (id === null) return;
    let live = true;
    void iconFor(id).then((src) => {
      if (live) setIcon({ id, src });
    });
    return () => {
      live = false;
    };
  }, [id]);
  return icon !== null && icon.id === id ? icon.src : null;
}
