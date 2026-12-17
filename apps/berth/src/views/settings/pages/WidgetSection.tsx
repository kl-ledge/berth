import type { ReactNode } from "react";
import type { WidgetSection as Kind } from "../jump";

/**
 * One widget's options, as a titled section of the Widgets page: its name, a line about it, then its cards.
 * @param props - `kind`, the widget (the anchor a jump scrolls to), `title`, `subtitle` and the section's `children`
 * (a {@link Group} and an optional caption).
 * @returns The section.
 */
export function WidgetSection({ kind, title, subtitle, children }: { kind: Kind; title: string; subtitle: string; children: ReactNode }) {
  return (
    <section className="berth-wsection" data-section={kind} aria-label={title}>
      <header className="berth-wsection-head">
        <h2>{title}</h2>
        <p>{subtitle}</p>
      </header>
      {children}
    </section>
  );
}
