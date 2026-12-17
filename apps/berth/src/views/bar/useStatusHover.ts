import { useCallback, useEffect, useRef, type PointerEvent } from "react";
import { intents, type StatusHover, type StatusItem } from "../../lib/ipc";
import { nextStamp } from "../dock/stamp";
import { send } from "./send";

/** The pointer handlers that report the hovered status pictogram; they go on the status group. */
export interface StatusHoverHandlers {
  /** Reports the pictogram the pointer entered, or nothing when it entered the space between them. */
  onPointerOver: (event: PointerEvent<HTMLElement>) => void;
  /** Reports that the pointer left the group. */
  onPointerOut: (event: PointerEvent<HTMLElement>) => void;
  /** Closes the bubble at once. */
  onPointerDown: () => void;
}

const ITEMS: readonly string[] = ["volume", "network", "battery"] satisfies StatusItem[];

/**
 * Tells Rust which status pictogram the pointer rests on, so that it can open the bubble
 * under it. Each pictogram is an element marked `data-status-item`; the pictogram is sent
 * with its centre when it changes, and `null` when the pointer goes between two
 * pictograms, off the group, out of the window, or when the window loses the focus, but
 * only after a pictogram was sent. A press always sends a dismissal: Rust closes the
 * bubble and waits for the pointer to leave the pictograms. Each message is stamped
 * ({@link nextStamp}), so that Rust can drop one that arrives late.
 * @returns The status group's handlers.
 */
export function useStatusHover(): StatusHoverHandlers {
  const last = useRef<StatusItem | null>(null);

  const report = useCallback((hover: StatusHover | null) => {
    const item = hover?.item ?? null;
    if (last.current === item) return;
    last.current = item;
    send("bar_status_hover", intents.barStatusHover(hover, nextStamp()));
  }, []);

  useEffect(() => {
    const away = () => report(null);
    const root = document.documentElement;
    root.addEventListener("mouseleave", away);
    window.addEventListener("blur", away);
    return () => {
      root.removeEventListener("mouseleave", away);
      window.removeEventListener("blur", away);
    };
  }, [report]);

  return {
    onPointerOver: (event) => {
      const span = (event.target as Element).closest<HTMLElement>("[data-status-item]");
      const item = span?.dataset.statusItem;
      if (!span || item === undefined || !ITEMS.includes(item)) return report(null);
      const rect = span.getBoundingClientRect();
      report({ item: item as StatusItem, center: rect.left + rect.width / 2 });
    },
    onPointerOut: (event) => {
      const next = event.relatedTarget;
      if (!(next instanceof Node) || !event.currentTarget.contains(next)) report(null);
    },
    onPointerDown: () => send("bar_status_dismiss", intents.barStatusDismiss(nextStamp())),
  };
}
