import { useCallback, useLayoutEffect, useState } from "react";
import { FrameHost } from "../widget/FrameHost";
import type { FrameEvent } from "../widget/frameLife";
import { LineHost } from "./LineHost";
import { parseHostMessage, type HostMessage, type ShowMessage } from "./hostMessages";

/** Tells the page around, at this document's own origin. */
const tell = (message: HostMessage) => window.parent.postMessage(message, window.location.origin);

/**
 * The page inside the settings' preview and inside the bar's hidden window (`view=preview-host`):
 * one installed widget's view in its frame. It is a document of its own because a page narrows once what it may frame, to one widget
 * ({@link FrameHost}), and the settings show many. It calls no command and reads no snapshot: the
 * settings page says what to draw, and is told how the view fares.
 * @returns The frame, over the whole page, once the settings page said what to show.
 */
export function PreviewHost() {
  const [shown, setShown] = useState<ShowMessage | null>(null);

  useLayoutEffect(() => {
    const onMessage = (event: MessageEvent<unknown>) => {
      if (event.source !== window.parent || event.origin !== window.location.origin) return;
      const message = parseHostMessage(event.data);
      if (message?.type !== "show") return;
      setShown((last) => {
        if (!last) return message;
        // This document may frame its first widget alone.
        if (last.widget.id !== message.widget.id) return last;
        // And for one use: its view is still to answer when the page goes from a tile to the bar.
        return (last.size === "bar") === (message.size === "bar") ? message : { ...message, size: last.size };
      });
    };
    window.addEventListener("message", onMessage);
    tell({ type: "hello" });
    return () => window.removeEventListener("message", onMessage);
  }, []);

  const look = shown?.root;
  useLayoutEffect(() => {
    if (!look) return;
    const root = document.documentElement;
    root.dataset.theme = look.theme;
    for (const [name, color] of Object.entries(look.accent)) root.style.setProperty(name, color);
  }, [look]);

  const onEvent = useCallback((event: FrameEvent) => {
    if (event === "failed" || event === "answered" || event === "stuck") tell({ type: "life", event });
  }, []);

  if (!shown || shown.phase === "ended") return null;
  if (shown.size === "bar")
    return <LineHost widget={shown.widget} now={shown.now} data={shown.data} phase={shown.phase} onEvent={onEvent} onSaid={tell} />;
  return <FrameHost id={null} widget={shown.widget} size={shown.size} now={shown.now} data={shown.data} phase={shown.phase} onEvent={onEvent} />;
}
