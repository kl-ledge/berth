import type { ReactNode } from "react";

/**
 * A card of settings rows (radius 12, the card fill, hairline border); consecutive rows
 * are separated by a rule. Under the glass the card is a wash over the window's fill.
 * @param props - The rows, and `target` when this is the card a widget menu lights.
 * @returns The card, with `data-target=""` when it is the target.
 */
export function Group({ children, target = false }: { children: ReactNode; target?: boolean }) {
  return (
    <div className="berth-group" data-target={target ? "" : undefined}>
      {children}
    </div>
  );
}
