import { useContext, useEffect, useRef, useState } from "react";
import { WidgetActionsContext } from "./actions";

/** One answer of the source: the id asked, and its URL or `null` for none. */
type Answer = { id: string; url: string | null };

/**
 * An image the widget's source serves, as a data URL, fetched with the source's
 * `image` action. Each hook asks when its id changes, and asks again when
 * `retryKey` changes while the last answer was no image (the source may have
 * gained it since, once the client opened); an image already resolved is not
 * asked again. A reply for an id that is no longer current is dropped, and a
 * reply that is not a `data:` string, or a failed `send`, reads as no image.
 * @param id - The source's image id, `null` when there is nothing to show.
 * @param retryKey - Any value that changes when a missing image is worth asking for again.
 * @returns The image's URL, or `null` while it is fetched or when there is none.
 */
export function useSourceImage(id: string | null, retryKey?: string): string | null {
  const { send } = useContext(WidgetActionsContext);
  const [image, setImage] = useState<Answer | null>(null);
  // The last answer, read by the effect without making it depend on the state it sets.
  const last = useRef<Answer | null>(null);
  useEffect(() => {
    if (id === null) return;
    const known = last.current;
    if (known !== null && known.id === id && known.url !== null) return;
    let live = true;
    const settle = (url: string | null) => {
      if (!live) return;
      last.current = { id, url };
      setImage(last.current);
    };
    send("image", { id }).then(
      (reply) => settle(typeof reply === "string" && reply.startsWith("data:") ? reply : null),
      (error: unknown) => {
        console.error("image failed", error);
        settle(null);
      },
    );
    return () => {
      live = false;
    };
  }, [id, retryKey, send]);
  return image !== null && image.id === id ? image.url : null;
}
