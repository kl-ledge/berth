import type { ReactNode } from "react";

/**
 * A settings page: its title and subtitle, which also drag the window, above its
 * content, which scrolls when it is taller than the window.
 * @param props - `title`, `subtitle` (may be empty) and the page's `children`.
 */
export function Page({ title, subtitle, children }: { title: string; subtitle: string; children: ReactNode }) {
  return (
    <>
      <header className="berth-set-head" data-tauri-drag-region>
        <h1>{title}</h1>
        {subtitle && <p>{subtitle}</p>}
      </header>
      <div className="berth-set-body">{children}</div>
    </>
  );
}
