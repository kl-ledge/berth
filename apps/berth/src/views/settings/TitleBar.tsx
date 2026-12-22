import { getCurrentWindow } from "@tauri-apps/api/window";
import { intents } from "../../lib/ipc";
import { Logo } from "./Logo";
import { send } from "./pages/send";

/**
 * The 48 px title bar: logo and « Réglages », the centred 380 px search, minimise, maximise or restore, and close.
 * Only the brand and the empty middle cells drag the window: the search and the buttons are
 * siblings of the drag cells, never inside one, since every child of a drag region lets the press through.
 * @param props - `maximized`, whether the window is; `query` in the search, and `onQuery`, called with each new query (`""` on Escape).
 * @returns The title bar.
 */
export function TitleBar({ maximized, query, onQuery }: { maximized: boolean; query: string; onQuery: (query: string) => void }) {
  return (
    <header className="berth-set-title">
      <div className="berth-set-brand" data-tauri-drag-region>
        <Logo size={18} />
        <span>Réglages</span>
      </div>
      <label className="berth-set-search">
        <svg aria-hidden="true" width="14" height="14" viewBox="0 0 24 24">
          <circle cx="11" cy="11" r="7" />
          <path d="M20 20l-3.5-3.5" />
        </svg>
        <input
          type="search"
          aria-label="Chercher un réglage"
          placeholder="Chercher un réglage (dock, couleur, démarrage…)"
          value={query}
          onChange={(event) => onQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key !== "Escape") return;
            event.preventDefault();
            onQuery("");
          }}
        />
      </label>
      <div className="berth-set-controls">
        <div className="berth-set-grip" data-tauri-drag-region />
        <button
          type="button"
          className="berth-set-winbtn"
          aria-label="Réduire les réglages"
          onClick={() => send("minimize", getCurrentWindow().minimize())}
        >
          <svg aria-hidden="true" width="12" height="12" viewBox="0 0 12 12">
            <path d="M2 6h8" />
          </svg>
        </button>
        <button
          type="button"
          className="berth-set-winbtn"
          aria-label={maximized ? "Restaurer les réglages" : "Agrandir les réglages"}
          onClick={() => send("toggle_maximize", getCurrentWindow().toggleMaximize())}
        >
          <svg aria-hidden="true" width="12" height="12" viewBox="0 0 12 12">
            {maximized ? <path d="M2 4.5h5.5V10H2zM4.5 4.5V2H10v5.5H7.5" /> : <path d="M2.5 2.5h7v7h-7z" />}
          </svg>
        </button>
        <button
          type="button"
          className="berth-set-winbtn"
          aria-label="Fermer les réglages"
          onClick={() => send("close_settings", intents.closeSettings())}
        >
          <svg aria-hidden="true" width="12" height="12" viewBox="0 0 12 12">
            <path d="M2.5 2.5l7 7M9.5 2.5l-7 7" />
          </svg>
        </button>
      </div>
    </header>
  );
}
