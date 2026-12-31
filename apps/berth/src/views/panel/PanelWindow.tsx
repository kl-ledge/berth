import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import { intents, type CardSize, type PanelClose } from "../../lib/ipc";
import { glassRadius, POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlass } from "../../lib/useGlass";
import { useRootMotion } from "../../lib/motion";
import { usePopupMotion } from "../../lib/popupMotion";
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

/** The card's size in whole CSS px, as the window is fitted to it; measured in phase `before`, untransformed. */
function sizeOf(card: Element | null | undefined): CardSize {
  const box = card?.getBoundingClientRect();
  return { width: Math.ceil(box?.width ?? 0), height: Math.ceil(box?.height ?? 0) };
}

/** The card's layout size in whole CSS px from a resize entry: its border box ignores a running transform. */
function observedSize(entry: ResizeObserverEntry): CardSize | null {
  const box = entry.borderBoxSize[0];
  return box ? { width: Math.ceil(box.inlineSize), height: Math.ceil(box.blockSize) } : null;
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
 * only while Rust reports the window's glass on ({@link POPUP_GLASS_EVENT}). The card is
 * measured untransformed (phase `before`) and pops from its bar button once Rust shows
 * the window ({@link usePopupMotion}). Closing (Escape, a press outside, a choice) tells
 * Rust at once, naming the opening so that a late close never takes a newer one, and
 * plays the exit: the card stays, inert, until its exit ends (at once under `none`); an
 * application menu left without an application, or a list without hidden icons, closes.
 * When Rust closes the panel itself ({@link PANEL_CLOSED_EVENT}), the view takes it off
 * too, after the exit Rust asked for if any, so that a hidden window runs nothing (the
 * clock's ticking, a resize, a stale close).
 * @param props - `opening`: the first opening, from the window's address.
 * @returns The panel of the latest opening.
 */
export function PanelWindow({ opening: first }: { opening: PanelOpening }) {
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.worn.windows);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(POPUP_GLASS_EVENT, intents.popupGlass);
  const [opening, setOpening] = useState(first);
  // Rust may answer `show_panel` with an opening event: it must find the listener in place.
  const [listening, setListening] = useState(false);
  // The opening (its count) whose panel said it is final, and the one this view closed.
  const [ready, setReady] = useState(-1);
  const [closed, setClosed] = useState(-1);
  const frame = useRef<HTMLDivElement>(null);
  // The card, read when Rust shows the window.
  const card = useMemo(
    () => ({
      get current() {
        return frame.current?.querySelector<HTMLElement>(".berth-panel") ?? null;
      },
    }),
    [],
  );
  const motion = usePopupMotion("pop", card);
  const { leave, reset } = motion;

  useEffect(() => {
    let live = true;
    const unlisten = listen<unknown>(PANEL_EVENT, (event) => {
      if (!isPanelOpening(event.payload)) return;
      // The new card is measured untransformed before it enters.
      reset();
      setOpening(event.payload);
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
  }, [reset]);

  const { count } = opening;
  // The opening already closed, read by a close that comes during the exit (a press on the leaving card).
  const closedNow = useRef(closed);
  useLayoutEffect(() => {
    closedNow.current = closed;
  }, [closed]);
  // The panel's own close: the state changes at once, the card plays its exit. Once only.
  const off = useCallback(() => {
    if (closedNow.current === count) return false;
    closedNow.current = count;
    setClosed(count);
    leave();
    return true;
  }, [count, leave]);
  const close = useCallback(
    (choice: PanelClose) => {
      if (off()) send("close_panel", intents.closePanel(choice, count));
    },
    [count, off],
  );
  const actions = useMemo<PanelActions>(
    () => ({
      dismiss: () => close("dismiss"),
      page: () => close("page"),
      chosen: () => void off(),
      walk: (step) => send("walk_panel", intents.walkPanel(step)),
      ready: () => setReady(count),
    }),
    [close, off, count],
  );

  const open = closed !== count;
  const drawn = snapshot && (open || motion.phase === "out") ? panelOf(snapshot, opening, actions) : null;
  const gone = open && drawn !== null && drawn.node === null;
  const final = open && drawn !== null && drawn.node !== null && (drawn.instant || ready === count);

  useEffect(() => {
    if (gone) actions.dismiss();
  }, [gone, actions]);

  useEffect(() => {
    if (!final || !listening || !motion.listening) return;
    const box = card.current;
    let shown = sizeOf(box);
    send("show_panel", intents.showPanel(count, shown));
    if (!box || typeof ResizeObserver === "undefined") return;
    // The control center's output list, a list that loads: the window follows the card,
    // measured by its layout box, which the entrance's scale does not change.
    const observer = new ResizeObserver(([entry]) => {
      const size = entry ? observedSize(entry) : null;
      if (!size || (size.width === shown.width && size.height === shown.height)) return;
      shown = size;
      send("show_panel", intents.showPanel(count, size));
    });
    observer.observe(box);
    return () => observer.disconnect();
  }, [card, count, final, listening, motion.listening]);

  const { style, ...frameProps } = motion.frameProps;
  return (
    <div
      ref={frame}
      className="berth-panel-window"
      data-glass={glass ? "on" : undefined}
      {...frameProps}
      style={{ ...style, "--glass-radius": glassRadius(100) } as CSSProperties}
    >
      {drawn?.node}
    </div>
  );
}
