import type { Kind } from "../../lib/ipc";

/** Stroke paths on a 24 × 24 grid, in the style of the mockup's loupe. */
const PATHS: Record<Exclude<Kind, "app">, string> = {
  // The sliders of the mockup's « Général » settings page: settings pages carry no icon.
  setting: "M4 7h10M18 7h2M4 17h2M10 17h10M16 5v4M8 15v4",
  file: "M7 3h7l4 4v14H7zM14 3v4h4",
  calc: "M6 9h12M6 15h12",
  web: "M12 3a9 9 0 100 18 9 9 0 000-18M3 12h18M12 3c2.5 2.5 3.5 5.5 3.5 9s-1 6.5-3.5 9M12 3C9.5 5.5 8.5 8.5 8.5 12s1 6.5 3.5 9",
};

/** The magnifier at the start of the field. */
const LOUPE = "M11 4a7 7 0 100 14 7 7 0 000-14M16 16l4 4";

/**
 * The decorative magnifier of the search field, 18 px.
 * @returns The icon, hidden from assistive technologies.
 */
export function Loupe() {
  return (
    <svg className="berth-search-loupe" aria-hidden="true" width="18" height="18" viewBox="0 0 24 24">
      <path d={LOUPE} />
    </svg>
  );
}

/**
 * The 22 px box of a result that has no icon of its own (every kind but applications).
 * @param props - `kind` of the result.
 * @returns The decorative glyph.
 */
export function KindGlyph({ kind }: { kind: Exclude<Kind, "app"> }) {
  return (
    <span className="berth-search-icon berth-search-glyph" aria-hidden="true">
      <svg width="18" height="18" viewBox="0 0 24 24">
        <path d={PATHS[kind]} />
      </svg>
    </span>
  );
}
