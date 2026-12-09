import type { ReactNode } from "react";

/**
 * A 16 px stroked pictogram for the control center, from one SVG path of the mockup.
 * @param props - `d`: the path, in a 24 × 24 box.
 * @returns The decorative pictogram.
 */
export function Glyph({ d }: { d: string }) {
  return (
    <svg
      aria-hidden="true"
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d={d} />
    </svg>
  );
}

/**
 * The round 32 px chip that carries a setting's pictogram: coral when the setting is on.
 * It is decorative; the button around it carries the name and the state.
 * @param props - `on`: whether the setting is on; `children`: the 16 px pictogram.
 * @returns The chip.
 */
export function Chip({ on, children }: { on: boolean; children: ReactNode }) {
  return (
    <span className="berth-cc-chip" aria-hidden="true" data-on={on}>
      {children}
    </span>
  );
}
