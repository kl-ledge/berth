import { useId, type ReactNode } from "react";

/**
 * A titled part of a page about widgets: its title, a line under it if any, then its cards.
 * @param props - `title`, `subtitle`, `name` (what a jump scrolls to) and the `children`.
 * @returns The section.
 */
export function Section({ title, subtitle, name, children }: { title: string; subtitle?: string | undefined; name?: string; children: ReactNode }) {
  const id = useId();
  return (
    <section className="berth-wsection" data-section={name} aria-labelledby={id}>
      <header className="berth-wsection-head">
        <h2 id={id}>{title}</h2>
        {subtitle && <p>{subtitle}</p>}
      </header>
      {children}
    </section>
  );
}
