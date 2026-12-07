import { useEffect, useRef, useState } from "react";

/**
 * Images served by Rust as data URLs, by image id: each id is asked for once, while it is
 * in use; an id that leaves `ids` is forgotten. An id still loading is absent; one Rust
 * no longer has maps to `null`.
 * @param ids - Every image id on screen; `null` entries (no image yet) are skipped.
 * @param read - The intent that serves one image, a stable function such as `intents.trayImage`.
 * @param name - The command's name, for the log of a failed read.
 * @returns The images received so far.
 */
export function useImages(
  ids: readonly (string | null)[],
  read: (id: string) => Promise<string | null>,
  name: string,
): ReadonlyMap<string, string | null> {
  const [images, setImages] = useState<ReadonlyMap<string, string | null>>(new Map());
  const asked = useRef(new Set<string>());
  // A string dependency: each snapshot brings a new array with the same ids.
  const key = ids.filter((id) => id !== null).join("\n");

  useEffect(() => {
    const current = new Set(key === "" ? [] : key.split("\n"));
    for (const id of asked.current) if (!current.has(id)) asked.current.delete(id);
    setImages((previous) => {
      const kept = [...previous].filter(([id]) => current.has(id));
      return kept.length === previous.size ? previous : new Map(kept);
    });
    for (const id of current) {
      if (asked.current.has(id)) continue;
      asked.current.add(id);
      read(id).then(
        (url) => {
          if (asked.current.has(id)) setImages((previous) => new Map(previous).set(id, url));
        },
        (error: unknown) => console.error(`${name} failed`, error),
      );
    }
  }, [key, read, name]);

  return images;
}
