import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import { intents, type CardSize, type PanelClose } from "../../lib/ipc";
import { glassRadius, POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlass } from "../../lib/useGlass";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { useSnapshot } from "../../lib/useSnapshot";
import { send } from "../bar/send";
import { panelOf, type PanelActions } from "./content";
import { isPanelOpening, type PanelOpening } from "./opening";
import "../bar/bar.css";
import "./panel.css";

export type { PanelOpening } from "./opening";

/** Event by which Rust opens the panel window on another panel; its payload is a {@link PanelOpening}. */
export const PANEL_EVENT = "berth://panel";

/** Event by which Rust tells the view it closed the panel; its payload is the closed opening's count. */
export const PANEL_CLOSED_EVENT = "berth://panel-closed";

/** The card's size in whole CSS px, as the window is fitted to it. */
function sizeOf(card: Element | null | undefined): CardSize {
  const box = card?.getBoundingClientRect();
  return { width: Math.ceil(box?.width ?? 0), height: Math.ceil(box?.height ?? 0) };
}

/**
 * The view of the bar's panel window: the Berth menu, the application's menus,
 * « Fenêtre », « Aide », the hidden notification icons, the control center or the clock
 * panel, as a card of its own under the bar (spec § 7). Rust opens it hidden on an
 * opening (the address's first, then {@link PANEL_EVENT}); once it listens for openings
 * and has drawn that one (« Fenêtre » once its windows are listed), the view asks to be
 * shown with its card's size and the opening's count, so the previous panel never
 * flashes and the window fits the card; a card that changes size later asks again. The
 * card wears the snapshot's surface; under glass the window is the card alone, see-through
 * only while Rust reports the window's glass on ({@link POPUP_GLASS_EVENT}). Closing
 * (Escape, a press outside, a choice) takes the panel off at once and tells Rust, naming
 * the opening so that a late close never takes a newer one; an application menu left
 * without an application, or a list without hidden icons, closes. When Rust closes the
 * panel itself ({@link PANEL_CLOSED_EVENT}), the view takes it off too, so that a hidden
 * window runs nothing (the clock's ticking, a resize, a stale close).
 * @param props - `opening`: the first opening, from the window's address.
 * @returns The panel of the latest opening.
 */
export function PanelWindow({ opening: first }: { opening: PanelOpening }) {
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.glassPct);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(POPUP_GLASS_EVENT, intents.popupGlass);
  const [opening, setOpening] = useState(first);
  // Rust may answer `show_panel` with an opening event: it must find the listener in place.
  const [listening, setListening] = useState(false);
  // The opening (its count) whose panel said it is final, and the one this view closed.
  const [ready, setReady] = useState(-1);
  const [closed, setClosed] = useState(-1);
  const frame = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let live = true;
    const unlisten = listen<unknown>(PANEL_EVENT, (event) => {
      if (isPanelOpening(event.payload)) setOpening(event.payload);
    });
    const unlistenClosed = listen<unknown>(PANEL_CLOSED_EVENT, (event) => {
      if (typeof event.payload === "number") setClosed(event.payload);
    });
    void Promise.all([unlisten, unlistenClosed]).then(() => {
      if (live) setListening(true);
    });
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
      void unlistenClosed.then((stop) => stop());
    };
  }, []);

  const { count } = opening;
  const close = useCallback(
    (choice: PanelClose) => {
      setClosed(count);
      send("close_panel", intents.closePanel(choice, count));
    },
    [count],
  );
  const actions = useMemo<PanelActions>(
    () => ({
      dismiss: () => close("dismiss"),
      page: () => close("page"),
      chosen: () => setClosed(count),
      walk: (step) => send("walk_panel", intents.walkPanel(step)),
      ready: () => setReady(count),
    }),
    [close, count],
  );

  const drawn = snapshot && closed !== count ? panelOf(snapshot, opening, actions) : null;
  const gone = drawn !== null && drawn.node === null;
  const final = drawn !== null && drawn.node !== null && (drawn.instant || ready === count);

  useEffect(() => {
    if (gone) actions.dismiss();
  }, [gone, actions]);

  useEffect(() => {
    if (!final || !listening) return;
    const card = frame.current?.querySelector(".berth-panel");
    let shown = sizeOf(card);
    send("show_panel", intents.showPanel(count, shown));
    if (!card || typeof ResizeObserver === "undefined") return;
    // The control center's output list, a list that loads: the window follows the card.
    const observer = new ResizeObserver(() => {
      const size = sizeOf(card);
      if (size.width === shown.width && size.height === shown.height) return;
      shown = size;
      send("show_panel", intents.showPanel(count, size));
    });
    observer.observe(card);
    return () => observer.disconnect();
  }, [count, final, listening]);

  return (
    <div
      ref={frame}
      className="berth-panel-window"
      data-glass={glass ? "on" : undefined}
      style={{ "--glass-radius": glassRadius(100) } as CSSProperties}
    >
      {drawn?.node}
    </div>
  );
}
