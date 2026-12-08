import { useContext, useEffect, useState } from "react";
import { WidgetActionsContext } from "../actions";

/**
 * The cover for `artId` as a data URL, fetched from the app once per id: the
 * snapshot carries only the id. A reply for an id that is no longer current is
 * dropped, so a slow answer never shows the previous track's cover.
 * @param artId - The cover's id from the snapshot, `null` when there is none.
 * @returns The cover's URL, or `null` while it is fetched or when there is none.
 */
export function useArt(artId: string | null): string | null {
  const { mediaArt } = useContext(WidgetActionsContext);
  const [art, setArt] = useState<{ id: string; url: string | null } | null>(null);
  useEffect(() => {
    if (artId === null) return;
    let live = true;
    mediaArt(artId).then(
      (url) => {
        if (live) setArt({ id: artId, url });
      },
      (error: unknown) => console.error("media_art failed", error),
    );
    return () => {
      live = false;
    };
  }, [artId, mediaArt]);
  return art !== null && art.id === artId ? art.url : null;
}
