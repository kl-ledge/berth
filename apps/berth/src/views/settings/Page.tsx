import type { ReactNode } from "react";

/**
 * A settings page: an optional breadcrumb, its title and subtitle (which drag the window),
 * then its content. The pane around it pads and scrolls; the page does neither.
 * @param props - `title`, `subtitle` (may be empty), `crumb` (widget pages: « Réglages › Widgets › » and the widget name) and the page's `children`.
 * @returns The page's header and body.
 */
export function Page({ title, subtitle, crumb, children }: { title: string; subtitle: string; crumb?: string; children: ReactNode }) {
  return (
    <>
      <header className="berth-set-head" data-tauri-drag-region>
        {crumb && <p className="berth-crumb">{crumb}</p>}
        <h1>{title}</h1>
        {subtitle && <p>{subtitle}</p>}
      </header>
      <div className="berth-set-body">{children}</div>
    </>
  );
}
