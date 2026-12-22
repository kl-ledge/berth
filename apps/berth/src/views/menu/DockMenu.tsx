import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { intents, type AppWindowItem } from "../../lib/ipc";
import type { DockItemView } from "../../lib/snapshot";
import "./menu.css";
import { close, next, send } from "./rows";
import { separatorAction } from "./separator";

/** An app of the dock, as the snapshot lists it. */
export type DockApp = Extract<DockItemView, { kind: "app" }>;

/** The rows the arrows stop on, top to bottom. */
function stops(menu: HTMLElement): HTMLElement[] {
  return Array.from(menu.querySelectorAll<HTMLElement>('[role^="menuitem"]'));
}

/** Returns a row's click handler: sends the command, then closes the menu. */
function act(name: string, call: () => Promise<unknown>) {
  return () => {
    send(name, call());
    close();
  };
}

/** What a {@link DockCard} needs. */
interface DockCardProps {
  /** The menu's accessible name. */
  label: string;
  /** Whether every row is there: the card then focuses its first row and calls `onReady`, once. */
  ready: boolean;
  /** Called once the card is final, so that the window can be fitted to it and shown. */
  onReady: () => void;
  /** The rows. */
  children: ReactNode;
}

/**
 * The card of a dock menu: ↑ and ↓ move between its rows, wrapping; Enter and Space
 * choose; Escape closes.
 */
function DockCard({ label, ready, onReady, children }: DockCardProps) {
  const menu = useRef<HTMLDivElement>(null);
  const told = useRef(false);

  useLayoutEffect(() => {
    if (!ready || told.current || !menu.current) return;
    told.current = true;
    stops(menu.current)[0]?.focus();
    onReady();
  }, [ready, onReady]);

  const onKeyDown = (event: KeyboardEvent) => {
    const root = menu.current;
    const active = document.activeElement;
    if (!root) return;
    switch (event.key) {
      case "ArrowDown":
      case "ArrowUp":
        next(stops(root), active, event.key === "ArrowDown" ? 1 : -1)?.focus();
        break;
      case "Enter":
      case " ":
        // Handled here so that the native activation of a focused button does not fire twice.
        if (active instanceof HTMLElement && root.contains(active)) active.click();
        break;
      case "Escape":
        close();
        break;
      default:
        return;
    }
    event.preventDefault();
  };

  return (
    <div ref={menu} className="berth-menu berth-dock-menu" role="menu" aria-label={label} onKeyDown={onKeyDown}>
      {children}
    </div>
  );
}

/** What a {@link DockMenu} needs. */
export interface DockMenuProps {
  /** The app the menu acts on, as the dock it was opened from shows it: `running` there. */
  app: DockApp;
  /** The monitor of that dock, whose windows the menu is about. */
  monitor: string | null;
  /** Whether the app has a window on any screen. */
  open: boolean;
  /** Whether another pinned app comes after it. */
  pinnedFollows: boolean;
  /** Called once the card is final. */
  onReady: () => void;
}

/**
 * The right-click menu of a dock app, top to bottom: its name; its windows, the one in
 * front marked, each bringing its window forward; « Nouvelle fenêtre »; for a pinned app,
 * the separator after it, hidden when adding one would do nothing (no pinned app
 * follows); keeping it in the dock or unpinning it; « Fermer » when it has windows on
 * this dock's screen: those listed may all be on another one.
 * The pending UAC prompt, no app, has its name and its windows only.
 * The windows are asked for each time the menu opens, since their ids last only
 * until the next list; the card is ready once they came. Remount it (new `key`) for each
 * opening.
 * @param props - See {@link DockMenuProps}.
 * @returns The menu's card.
 */
export function DockMenu({ app, monitor, open, pinnedFollows, onReady }: DockMenuProps) {
  const [windows, setWindows] = useState<AppWindowItem[] | null>(open ? null : []);

  useEffect(() => {
    if (!open) return;
    let live = true;
    intents.dockWindows(app.key, monitor).then(
      (list) => {
        if (live) setWindows(list);
      },
      (error: unknown) => {
        console.error("dock_windows failed", error);
        if (live) setWindows([]);
      },
    );
    return () => {
      live = false;
    };
  }, [app.key, monitor, open]);

  const list = windows ?? [];
  return (
    <DockCard label={app.name} ready={windows !== null} onReady={onReady}>
      <div className="berth-mh berth-ellipsis" aria-hidden="true">
        {app.name}
      </div>
      {list.length > 0 && (
        <div className="berth-dock-windows" role="group" aria-label="Fenêtres">
          {list.map((window) => (
            <button
              key={window.id}
              type="button"
              className="berth-mi"
              role="menuitemradio"
              aria-checked={window.current}
              tabIndex={-1}
              onClick={act("dock_activate_window", () => intents.dockActivateWindow(window.id))}
            >
              <span className="berth-ellipsis">{window.title}</span>
              <span className="berth-mi-dot" aria-hidden="true" data-current={window.current} />
            </button>
          ))}
        </div>
      )}
      {!app.prompt && <AppActions app={app} monitor={monitor} pinnedFollows={pinnedFollows} hasWindows={list.length > 0} />}
    </DockCard>
  );
}

/**
 * The rows of {@link DockMenu} after an app's windows: « Nouvelle fenêtre », the separator,
 * the pin and « Fermer », each behind a rule when there are windows.
 * @param props - `app`, `monitor`, `pinnedFollows` as for {@link DockMenu}; `hasWindows`,
 * whether windows are listed above.
 * @returns The rows.
 */
function AppActions({ app, monitor, pinnedFollows, hasWindows }: Pick<DockMenuProps, "app" | "monitor" | "pinnedFollows"> & { hasWindows: boolean }) {
  return (
    <>
      {hasWindows && <div className="berth-rule" role="separator" />}
      <button
        type="button"
        className="berth-mi"
        role="menuitem"
        tabIndex={-1}
        onClick={act("dock_click", () => intents.dockClick(app.key, true, monitor))}
      >
        Nouvelle fenêtre
      </button>
      {separatorAction(app.pinned, app.separatorAfter, pinnedFollows) && (
        <button
          type="button"
          className="berth-mi"
          role="menuitem"
          tabIndex={-1}
          onClick={act("dock_separator", () => intents.dockSeparator(app.key, !app.separatorAfter))}
        >
          {app.separatorAfter ? "Retirer le séparateur après" : "Ajouter un séparateur après"}
        </button>
      )}
      {!app.files && (
        <button
          type="button"
          className="berth-mi"
          role="menuitem"
          tabIndex={-1}
          onClick={act("dock_pin", () => intents.dockPin(app.key, !app.pinned))}
        >
          {app.pinned ? "Désépingler du dock" : "Garder dans le dock"}
        </button>
      )}
      {app.running && hasWindows && (
        <>
          <div className="berth-rule" role="separator" />
          <button
            type="button"
            className="berth-mi"
            role="menuitem"
            tabIndex={-1}
            onClick={act("dock_close", () => intents.dockClose(app.key, monitor))}
          >
            Fermer
          </button>
        </>
      )}
    </>
  );
}

/**
 * The right-click menu of the dock's shell around the icons: « Réglages du dock… », which
 * opens the Dock page of the settings. Ready as soon as it is drawn.
 * @param props - `onReady`, called once the card is final.
 * @returns The menu's card.
 */
export function DockBackgroundMenu({ onReady }: { onReady: () => void }) {
  return (
    <DockCard label="Menu du dock" ready onReady={onReady}>
      <button type="button" className="berth-mi" role="menuitem" tabIndex={-1} onClick={act("open_settings", () => intents.openSettings("dock"))}>
        Réglages du dock…
      </button>
    </DockCard>
  );
}
