import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState, type CSSProperties, type RefObject } from "react";
import { intents } from "./ipc";

/** Rust's event: the popup window is shown, with the anchor it grows from. */
export const POPUP_SHOWN_EVENT = "berth://popup-shown";
/** Rust's event: the popup is asked to leave; the payload is the token to answer with. */
export const POPUP_OUT_EVENT = "berth://popup-out";

/** `before` the window shows, `in` while it is up, `out` while it plays its exit. */
export type PopupPhase = "before" | "in" | "out";
/** How the card enters and leaves: `pop` grows from its anchor, `rise` slides up. */
export type PopupFrom = "pop" | "rise";
/** The payload of `berth://popup-shown`: the anchor, physical px from the window's top-left. */
export interface PopupShown {
  x: number;
  y: number;
}

/** The exits whose end the hook reports. */
export const OUT_ANIMATIONS: ReadonlySet<string> = new Set(["berth-pop-out", "berth-sink-out", "berth-fade-out"]);
/** Fallback end of an exit whose `animationend` never comes. */
export const OUT_FALLBACK_MS = 200;

/**
 * The anchor in CSS px from the card's top-left, clamped to the card.
 * @param shown - Rust's anchor, physical px from the window's top-left.
 * @param dpr - The window's device pixel ratio.
 * @param card - The card's offset box in CSS px.
 */
export function cardOrigin(
  shown: PopupShown,
  dpr: number,
  card: { left: number; top: number; width: number; height: number },
): { x: number; y: number } {
  const clamp = (value: number, max: number) => Math.min(Math.max(value, 0), max);
  return { x: clamp(shown.x / dpr - card.left, card.width), y: clamp(shown.y / dpr - card.top, card.height) };
}

/**
 * Drives a popup card's enter and exit from Rust's events. Spread `frameProps` on the card
 * the stylesheet animates; keep the card mounted through `out`.
 * @param from - How the card enters and leaves.
 * @param card - The card, measured for the anchor.
 */
export function usePopupMotion(
  from: PopupFrom,
  card: RefObject<HTMLElement | null>,
): {
  phase: PopupPhase;
  /** Both listeners stand: the window may ask to be shown. */
  listening: boolean;
  /** The view closes the popup itself. */
  leave: () => void;
  /** A new opening is about to be measured. */
  reset: () => void;
  frameProps: {
    "data-popup-phase": PopupPhase;
    "data-popup-from": PopupFrom;
    "aria-hidden"?: true;
    inert?: true;
    style: CSSProperties;
    onAnimationEnd: (event: { animationName: string }) => void;
  };
} {
  const [phase, setPhase] = useState<PopupPhase>("before");
  const [origin, setOrigin] = useState<{ x: number; y: number } | null>(null);
  const [listening, setListening] = useState(false);
  const token = useRef<number | null>(null);
  /** An exit ended before its token came. */
  const endedEarly = useRef(false);

  const send = useCallback((value: number) => {
    token.current = null;
    endedEarly.current = false;
    void intents.popupOutDone(value);
  }, []);

  const end = useCallback(() => {
    setPhase("before");
    if (token.current === null) endedEarly.current = true;
    else send(token.current);
  }, [send]);

  useEffect(() => {
    let live = true;
    const stops: Array<() => void> = [];
    const watch = (name: string, handler: (payload: never) => void) =>
      listen<never>(name, (event) => handler(event.payload)).then((stop) => (live ? stops.push(stop) : stop()));
    void Promise.all([
      watch(POPUP_SHOWN_EVENT, (shown: PopupShown) => {
        const box = card.current;
        const rect = box
          ? { left: box.offsetLeft, top: box.offsetTop, width: box.offsetWidth, height: box.offsetHeight }
          : { left: 0, top: 0, width: Infinity, height: Infinity };
        setOrigin(cardOrigin(shown, window.devicePixelRatio || 1, rect));
        token.current = null;
        endedEarly.current = false;
        setPhase("in");
      }),
      watch(POPUP_OUT_EVENT, (value: number) => {
        token.current = value;
        if (endedEarly.current) send(value);
        else setPhase("out");
      }),
    ])
      .then(() => live && setListening(true))
      // Logged, not thrown: `listening` stays false, so the view never asks to be shown.
      .catch((error: unknown) => console.error("popup motion: listen failed", error));
    return () => {
      live = false;
      stops.forEach((stop) => stop());
    };
  }, [card, send]);

  useEffect(() => {
    if (phase !== "out") return;
    const timer = setTimeout(end, OUT_FALLBACK_MS);
    return () => clearTimeout(timer);
  }, [phase, end]);

  const leave = useCallback(() => {
    token.current = null;
    endedEarly.current = false;
    setPhase(document.documentElement.dataset.motion === "none" ? "before" : "out");
  }, []);
  const reset = useCallback(() => {
    token.current = null;
    endedEarly.current = false;
    setPhase("before");
  }, []);

  const style: CSSProperties = origin ? ({ "--popup-ox": `${origin.x}px`, "--popup-oy": `${origin.y}px` } as CSSProperties) : {};
  return {
    phase,
    listening,
    leave,
    reset,
    frameProps: {
      "data-popup-phase": phase,
      "data-popup-from": from,
      ...(phase === "out" ? { "aria-hidden": true as const, inert: true as const } : {}),
      style,
      onAnimationEnd: (event) => {
        if (phase === "out" && OUT_ANIMATIONS.has(event.animationName)) end();
      },
    },
  };
}
