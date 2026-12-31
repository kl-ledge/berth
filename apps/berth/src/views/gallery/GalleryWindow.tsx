import { listen } from "@tauri-apps/api/event";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import { intents } from "../../lib/ipc";
import { useRootAccent } from "../../lib/accent";
import { useRootMotion } from "../../lib/motion";
import { usePopupMotion } from "../../lib/popupMotion";
import { glassRadius, POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useRootTheme } from "../../lib/theme";
import { useGlass } from "../../lib/useGlass";
import { useSnapshot } from "../../lib/useSnapshot";
import { Gallery } from "./Gallery";

/** Event by which Rust reopens the gallery window; its payload is `{ count }`. */
export const GALLERY_EVENT = "berth://gallery";
/** Event by which Rust says it takes the gallery off; without motion it is hidden at once, and nothing else says so. */
export const GALLERY_CLOSED_EVENT = "berth://gallery-closed";

/** Whether `payload` is the payload of {@link GALLERY_EVENT}. */
function isOpening(payload: unknown): payload is { count: number } {
  return typeof payload === "object" && payload !== null && typeof (payload as { count?: unknown }).count === "number";
}

/**
 * The view of the one reusable gallery window. Rust opens it hidden on an opening (the
 * URL's `count` first, then {@link GALLERY_EVENT}); once it listens and has the snapshot
 * (theme, surface, motion), the view asks to be shown, and Rust puts
 * the window, always the same size, above the dock. The card rises from the dock ({@link usePopupMotion}) and is
 * redrawn afresh at each opening; once it has left, it is unmounted. Escape, wherever the focus is in the window, closes it.
 * @param props - `count` of the first opening.
 * @returns The gallery of the latest opening.
 */
export function GalleryWindow({ count: initial }: { count: number }) {
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.worn.windows);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(POPUP_GLASS_EVENT, intents.popupGlass);
  const [count, setCount] = useState(initial);
  // Rust may answer `show_gallery` with an opening event: it must find the listener in place.
  const [listening, setListening] = useState(false);
  const frame = useRef<HTMLDivElement>(null);
  // The card, the frame's one child, read when Rust shows the window.
  const card = useMemo(
    () => ({
      get current() {
        return (frame.current?.firstElementChild as HTMLElement | null | undefined) ?? null;
      },
    }),
    [],
  );
  const motion = usePopupMotion("rise", card);
  const { reset } = motion;
  // Whether the card is gone: a hidden window keeps no preview running and no picture. The exit's
  // end takes it off (`out`, then `before` for the same opening); an opening or its show brings it back.
  const [gone, setGone] = useState(false);
  const [seen, setSeen] = useState({ phase: motion.phase, count });
  if (seen.phase !== motion.phase || seen.count !== count) {
    setSeen({ phase: motion.phase, count });
    setGone(seen.count === count && seen.phase === "out" && motion.phase === "before");
  }
  useEffect(() => {
    const unlisten = listen(GALLERY_CLOSED_EVENT, () => {
      if (document.documentElement.dataset.motion === "none") setGone(true);
    });
    return () => void unlisten.then((stop) => stop());
  }, []);
  // The phase, read by the show below without re-running it when the card enters or leaves.
  const phase = useRef(motion.phase);
  useLayoutEffect(() => {
    phase.current = motion.phase;
  }, [motion.phase]);

  useEffect(() => {
    let live = true;
    const unlisten = listen<unknown>(GALLERY_EVENT, (event) => {
      const next = event.payload;
      if (!isOpening(next)) return;
      // The new card starts over, before its entrance.
      reset();
      setCount(next.count);
    });
    void unlisten.then(() => {
      if (live) setListening(true);
    });
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, [reset]);

  const drawn = snapshot !== null;
  useEffect(() => {
    // Once per opening: a card already in was shown.
    if (!drawn || !listening || !motion.listening || phase.current !== "before") return;
    void intents.showGallery(count).catch((error: unknown) => console.error("show_gallery failed", error));
  }, [count, drawn, listening, motion.listening]);

  useEffect(() => {
    // On the window, not the card: Escape closes the gallery wherever its focus is.
    const onKeyDown = (event: KeyboardEvent) => {
      // While an input method composes, Escape is its own.
      if (event.key !== "Escape" || event.isComposing) return;
      event.preventDefault();
      void intents.closeGallery().catch((error: unknown) => console.error("close_gallery failed", error));
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const { style, ...frameProps } = motion.frameProps;
  return (
    <div ref={frame} data-glass={glass ? "on" : undefined} {...frameProps} style={{ ...style, "--glass-radius": glassRadius(100) } as CSSProperties}>
      {snapshot && !gone ? <Gallery key={count} snapshot={snapshot} /> : null}
    </div>
  );
}
