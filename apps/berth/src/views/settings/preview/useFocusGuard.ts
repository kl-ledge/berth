import { useEffect, useEffectEvent, useRef, type RefObject } from "react";

/** How often the focus is looked at, in milliseconds: no event tells of it while the window is not the active one. */
const LOOK_MS = 100;

/**
 * Gives the focus back when the page in `frame` takes it: what the person types next is for the
 * settings, not for a stranger's view. `inert` does not stop a view from calling `focus()`, since
 * it runs in a process of its own; the frame's policy does, on a WebView2 recent enough to know it.
 * @param frame - The preview's frame.
 * @param onStolen - Told each time, once the focus is back.
 */
export function useFocusGuard(frame: RefObject<HTMLIFrameElement | null>, onStolen: () => void): void {
  /** What had the focus in the settings at the last look, and the frame there was. */
  const had = useRef<{ active: Element | null; frame: HTMLIFrameElement | null }>({ active: null, frame: null });
  const look = useEffectEvent(() => {
    const { activeElement: active, body } = document;
    const before = had.current;
    const now = frame.current;
    const taken = now !== null && active === now;
    // A frame that goes while it has the focus leaves it to nobody.
    const dropped = active === body && before.frame !== null && before.frame !== now;
    before.frame = now;
    if (!taken && !dropped) {
      // Never another preview's: that is the one place the focus must not go back to.
      if (!active?.matches(".berth-xw-host")) before.active = active;
      return;
    }
    const { active: owner } = before;
    if (owner instanceof HTMLElement && owner !== body && owner.isConnected) owner.focus({ preventScroll: true });
    else if (taken) now.blur();
    if (taken) onStolen();
  });
  useEffect(() => {
    const again = () => look();
    // The window loses the focus to the frame as it would to another window. Not during the event: the
    // page would have its field back, and the frame still the keys.
    const later = () => void setTimeout(again);
    window.addEventListener("blur", later);
    document.addEventListener("focusin", again);
    const timer = setInterval(again, LOOK_MS);
    return () => {
      window.removeEventListener("blur", later);
      document.removeEventListener("focusin", again);
      clearInterval(timer);
    };
  }, []);
  // At once when the frame has just come or gone.
  useEffect(() => look());
}
