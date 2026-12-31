import { parseNetwork } from "@berth/widgets";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties } from "react";
import { intents, STATUS_ITEMS, type StatusTipContent } from "../../lib/ipc";
import { glassRadius, POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlass } from "../../lib/useGlass";
import { useRootMotion } from "../../lib/motion";
import { usePopupMotion } from "../../lib/popupMotion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { useSnapshot } from "../../lib/useSnapshot";
import { tipLines } from "../bar/control/tip";
import { send } from "../bar/send";
import "../bar/bar.css";
import "./statusTip.css";

/** Event by which Rust sends the bubble's view a new content; its payload is a {@link StatusTipContent}. */
export const STATUS_TIP_EVENT = "berth://status-tip";

/** Whether `value` has the shape of a {@link StatusTipContent}; what Rust sends is data, not trusted. */
function isStatusTipContent(value: unknown): value is StatusTipContent {
  if (typeof value !== "object" || value === null) return false;
  const content = value as Partial<StatusTipContent>;
  return typeof content.opening === "number" && STATUS_ITEMS.some((item) => item === content.item);
}

/** What Rust was last told: the card's size for an opening. */
interface Reported {
  opening: number;
  width: number;
  height: number;
}

/**
 * The view of the bar's status bubble: two lines on the value of the pictogram under the
 * pointer (the volume and the output, the network and its rates, the charge and its
 * state), read from the snapshot. Rust owns the opening, the window and its place, and
 * the window takes neither the pointer nor the focus. Rust opens the window hidden; the
 * view listens for contents, reads the current one, draws it, and, in a layout effect,
 * tells Rust the card's size for that opening; Rust shows the bubble then. The card
 * follows the snapshot: when its size changes, the view tells Rust again, which places it
 * anew. A pictogram whose hardware is absent draws nothing and tells nothing. The card
 * wears the snapshot's surface, see-through only while Rust reports the window's glass on
 * ({@link POPUP_GLASS_EVENT}); it enters and leaves with {@link usePopupMotion}, once per
 * hover of the pictograms: moving to a neighbour changes the card in place.
 * @returns The bubble of the latest content.
 */
export function StatusTipWindow() {
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.worn.windows);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(POPUP_GLASS_EVENT, intents.popupGlass);
  const [content, setContent] = useState<StatusTipContent | null>(null);
  const card = useRef<HTMLDivElement>(null);
  const reported = useRef<Reported | null>(null);
  const motion = usePopupMotion("pop", card);

  useEffect(() => {
    let live = true;
    let fresh = false;
    const unlisten = listen<unknown>(STATUS_TIP_EVENT, (event) => {
      if (!live || !isStatusTipContent(event.payload)) return;
      fresh = true;
      setContent(event.payload);
    });
    // Read once the listener stands: a content sent before it would be lost.
    void unlisten
      .then(() => intents.statusTipContent())
      .then(
        (first) => {
          // An event that came meanwhile is newer.
          if (live && !fresh && isStatusTipContent(first)) setContent(first);
        },
        (error: unknown) => console.error("status_tip_content failed", error),
      );
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, []);

  const lines = content && snapshot ? tipLines(content.item, snapshot.bar.status, parseNetwork(snapshot.widgets.network)) : null;

  const { listening } = motion;
  // After every render: a snapshot may change the lines, and with them the card's size.
  useLayoutEffect(() => {
    const box = card.current;
    if (!content || !box || !listening) return;
    // The computed size: the entrance scales the card while it plays, which the client
    // rectangle follows and this does not, and no render follows the entrance's end; the
    // offset size would round a fractional card down and clip it.
    const style = getComputedStyle(box);
    const width = Math.ceil(parseFloat(style.width));
    const height = Math.ceil(parseFloat(style.height));
    const last = reported.current;
    if (last && last.opening === content.opening && last.width === width && last.height === height) return;
    reported.current = { opening: content.opening, width, height };
    send("status_tip_ready", intents.statusTipReady(content.opening, { width, height }));
  });

  if (!lines) return null;
  const style = { "--glass-radius": glassRadius(100) } as CSSProperties;

  return (
    <div {...motion.frameProps}>
      <div ref={card} className="berth-panel berth-status-tip" data-glass={glass ? "on" : undefined} role="tooltip" style={style}>
        <span className="berth-status-tip-title">{lines.title}</span>
        {lines.rates ? (
          <span className="berth-status-tip-detail berth-status-tip-rates">
            <span>{lines.rates.down}</span>
            <span>{lines.rates.up}</span>
          </span>
        ) : lines.detail !== null ? (
          <span className="berth-status-tip-detail" data-low={lines.low ? "true" : undefined}>
            {lines.detail}
          </span>
        ) : null}
      </div>
    </div>
  );
}
