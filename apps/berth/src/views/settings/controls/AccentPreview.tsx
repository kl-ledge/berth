import type { CSSProperties } from "react";
import { inkOn } from "./hsv";

/**
 * A small preview of the accent where the chrome shows it: a switch on, a selected row, a
 * slider and the calendar's today. With `color`, it wears that colour on its own element (the
 * picker's colour before it is committed); without, it inherits the accent the window wears.
 * Decorative: hidden from screen readers, which hear the picker's values instead.
 * @param props - `color`, a pending `#rrggbb`, if any.
 */
export function AccentPreview({ color }: { color?: string | undefined }) {
  const style = color ? ({ "--at-coral": color, "--at-coral-ink": inkOn(color), "--primary": color } as CSSProperties) : undefined;
  return (
    <div className="berth-accent-preview" aria-hidden="true" style={style}>
      <span className="berth-preview-switch" data-part="switch">
        <span />
      </span>
      <span className="berth-preview-row" data-part="row">
        Ligne choisie
      </span>
      <span className="berth-preview-today" data-part="today">
        {new Date().getDate()}
      </span>
      <span className="berth-preview-slider" data-part="slider">
        <span />
      </span>
    </div>
  );
}
