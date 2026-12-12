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

/**
 * The settings sidebar: logo and « Réglages » (a drag handle for the window), then
 * one entry per page, the widgets' configurations indented under « Configuration »; the current one carries `aria-current="page"`.
 * @param props - The current `page`, and `onSelect`, called with the chosen page.
 */
export function Sidebar({ page, onSelect }: { page: SettingsPage; onSelect: (page: SettingsPage) => void }) {
  return (
    <aside className="berth-set-side">
      <div className="berth-set-brand" data-tauri-drag-region>
        <Logo size={16} />
        <span>Réglages</span>
      </div>
      <nav aria-label="Pages des réglages">
        {ENTRIES.map((entry, index) => [
          entry.sub && !ENTRIES[index - 1]?.sub && (
            <div key="configuration" className="berth-nv-section">
              Configuration
            </div>
          ),
          <button
            key={entry.page}
            type="button"
            className={entry.sub ? "berth-nv berth-nv-sub" : "berth-nv"}
            aria-current={entry.page === page ? "page" : undefined}
            onClick={() => onSelect(entry.page)}
          >
            <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24">
              <path d={entry.icon} />
            </svg>
            <span>{entry.label}</span>
          </button>,
        ])}
      </nav>
    </aside>
  );
}
