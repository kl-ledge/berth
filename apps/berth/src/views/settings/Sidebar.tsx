import { useEffect, useState } from "react";
import type { SettingsPage } from "../../lib/ipc";
import { Logo } from "./Logo";

/** The sidebar entries: page, label, the 24 × 24 icon path of the mockup, and whether it is a widget's configuration. */
const ENTRIES: readonly { page: SettingsPage; label: string; icon: string; sub?: true }[] = [
  {
    page: "appearance",
    label: "Apparence",
    icon: "M12 3a9 9 0 100 18 2 2 0 001.6-3.2 2 2 0 011.6-3.3H17a4 4 0 004-4c0-4.1-4-7.5-9-7.5zM7.5 11.5h.01M10 7.5h.01M14.5 7.5h.01",
  },
  { page: "topbar", label: "Barre du haut", icon: "M3 5h18v14H3zM3 9h18" },
  { page: "dock", label: "Dock", icon: "M3 5h18v14H3zM7 15h10" },
  { page: "widgets", label: "Widgets", icon: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z" },
  {
    page: "weather",
    label: "Météo",
    icon: "M12 4v2M12 18v2M4 12h2M18 12h2M6.3 6.3l1.4 1.4M16.3 16.3l1.4 1.4M6.3 17.7l1.4-1.4M16.3 7.7l1.4-1.4M12 9a3 3 0 100 6 3 3 0 000-6z",
    sub: true,
  },
  { page: "aircraft", label: "Avions", icon: "M21 15.5v-2l-8-5V4a1 1 0 00-2 0v4.5l-8 5v2l8-2.5V18l-2 1.5V21l3-1 3 1v-1.5L13 18v-5z", sub: true },
  {
    page: "lol",
    label: "League of Legends",
    icon: "M4 6l4-3 4 3 4-3 4 3v8l-8 7-8-7zM9 11h6",
    sub: true,
  },
  { page: "windows", label: "Fenêtres", icon: "M3 4h8v16H3zM13 4h8v7h-8zM13 13h8v7h-8z" },
  { page: "general", label: "Général", icon: "M4 7h10M18 7h2M4 17h2M10 17h10M16 5v4M8 15v4" },
  { page: "about", label: "À propos", icon: "M12 3a9 9 0 100 18 9 9 0 000-18zM12 11v6M12 7.5h.01" },
];

/** Id of the folded list of widget configurations, the target of the disclosure's `aria-controls`. */
const CONFIG_ID = "berth-nv-config";

/** One sidebar entry as a page button. */
function Entry({ entry, page, onSelect }: { entry: (typeof ENTRIES)[number]; page: SettingsPage; onSelect: (page: SettingsPage) => void }) {
  return (
    <button
      type="button"
      className={entry.sub ? "berth-nv berth-nv-sub" : "berth-nv"}
      aria-current={entry.page === page ? "page" : undefined}
      onClick={() => onSelect(entry.page)}
    >
      <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24">
        <path d={entry.icon} />
      </svg>
      <span>{entry.label}</span>
    </button>
  );
}

/**
 * The settings sidebar: logo and « Réglages » (a drag handle for the window), then
 * one entry per page; the widgets' configurations sit in a « Configuration des widgets » disclosure,
 * folded by default and opened whenever the current page is one of them. The current page carries `aria-current="page"`.
 * @param props - The current `page`, and `onSelect`, called with the chosen page.
 */
export function Sidebar({ page, onSelect }: { page: SettingsPage; onSelect: (page: SettingsPage) => void }) {
  const onWidgetPage = ENTRIES.some((entry) => entry.sub && entry.page === page);
  const [open, setOpen] = useState(onWidgetPage);
  // Rust can switch the open window to a widget page; show where it landed.
  useEffect(() => {
    if (onWidgetPage) setOpen(true);
  }, [onWidgetPage, page]);
  return (
    <aside className="berth-set-side">
      <div className="berth-set-brand" data-tauri-drag-region>
        <Logo size={16} />
        <span>Réglages</span>
      </div>
      <nav aria-label="Pages des réglages">
        {ENTRIES.map((entry, index) => [
          entry.sub && !ENTRIES[index - 1]?.sub && (
            <button
              key="configuration"
              type="button"
              className="berth-nv-section"
              aria-expanded={open}
              aria-controls={CONFIG_ID}
              aria-label="Configuration des widgets"
              onClick={() => setOpen(!open)}
            >
              <svg className="berth-nv-chevron" aria-hidden="true" width="12" height="12" viewBox="0 0 24 24">
                <path d="M9 6l6 6-6 6" />
              </svg>
              <span aria-hidden="true">Configuration</span>
            </button>
          ),
          !entry.sub && <Entry key={entry.page} entry={entry} page={page} onSelect={onSelect} />,
          entry.sub && !ENTRIES[index + 1]?.sub && (
            <div key="config-list" id={CONFIG_ID} hidden={!open}>
              {ENTRIES.filter((e) => e.sub).map((e) => (
                <Entry key={e.page} entry={e} page={page} onSelect={onSelect} />
              ))}
            </div>
          ),
        ])}
      </nav>
    </aside>
  );
}
