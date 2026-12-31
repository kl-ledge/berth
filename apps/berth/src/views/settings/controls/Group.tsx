import type { ReactNode } from "react";

/**
 * A card of settings rows (radius 12, the card fill, hairline border); consecutive rows
 * are separated by a rule. Under the glass the card is a wash over the window's fill.
 * @param props - The rows, `target` when this is the card a widget menu lights, and for a screen
 * reader a `label` with the id of the text that describes the card, `describedBy`.
 * @returns The card, with `data-target=""` when it is the target.
 */
export function Group(props: { children: ReactNode; target?: boolean; label?: string; describedBy?: string | undefined }) {
  const { children, target = false, label, describedBy } = props;
  return (
    <div
      className="berth-group"
      data-target={target ? "" : undefined}
      role={label === undefined ? undefined : "group"}
      aria-label={label}
      aria-describedby={describedBy}
    >
      {children}
    </div>
  );
}
