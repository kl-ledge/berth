import { useEffect, useState } from "react";

/**
 * The window's device pixel ratio (1.25 on a screen at 125 %), kept current when the
 * window moves to a screen at another scale or the screen's scale changes. A media query
 * on the current ratio fires once it stops matching; each change asks for a new one.
 * @returns Device pixels per CSS pixel, CSS `zoom` aside.
 */
export function useDevicePixelRatio(): number {
  const [ratio, setRatio] = useState(() => window.devicePixelRatio || 1);

  useEffect(() => {
    // Not every host has media queries (jsdom has none); the first ratio then stays.
    if (typeof window.matchMedia !== "function") return;
    const query = window.matchMedia(`(resolution: ${ratio}dppx)`);
    const update = () => setRatio(window.devicePixelRatio || 1);
    query.addEventListener("change", update);
    return () => query.removeEventListener("change", update);
  }, [ratio]);

  return ratio;
}
