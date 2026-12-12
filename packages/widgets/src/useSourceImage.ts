import { useContext, useEffect, useState } from "react";
import { WidgetActionsContext } from "./actions";

/**
 * An image the widget's source serves, as a data URL, fetched with the source's
 * `image` action once per id. A reply for an id that is no longer current is
 * dropped, and any reply that is not a `data:` string reads as no image.
 * @param id - The source's image id, `null` when there is nothing to show.
 * @returns The image's URL, or `null` while it is fetched or when there is none.
 */
export function useSourceImage(id: string | null): string | null {
  const { send } = useContext(WidgetActionsContext);
  const [image, setImage] = useState<{ id: string; url: string | null } | null>(null);
  useEffect(() => {
    if (id === null) return;
    let live = true;
    send("image", { id }).then(
      (reply) => {
        if (live) setImage({ id, url: typeof reply === "string" && reply.startsWith("data:") ? reply : null });
      },
      (error: unknown) => console.error("image failed", error),
    );
    return () => {
      live = false;
    };
  }, [id, send]);
  return image !== null && image.id === id ? image.url : null;
}
