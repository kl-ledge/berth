import type { WidgetManifest } from "@berth/widgets";
import { useLayoutEffect, useRef, type KeyboardEvent } from "react";
import { intents } from "../../../lib/ipc";
import { toggled } from "../../settings/pages/barWidgets";
import { cycleTab, PANEL_TAB_STOPS } from "../panelDialog";
import { send } from "../send";
import "./edit.css";

/** The drawer's width in CSS pixels, from the motion-menus mockup. */
export const BAR_EDIT_WIDTH = 640;

/** What a {@link BarEditDrawer} needs. */
export interface BarEditDrawerProps {
  /** The settings' `barWidgets`: the kinds already in the bar. */
  chosen: readonly string[];
  /** Every widget that has a line for the bar, Berth's first. */
  manifests: readonly WidgetManifest[];
  /** Whether the first button takes the focus (keyboard opening); otherwise the drawer does. */
  focusFirst: boolean;
  /** Closes the drawer, dismissed. */
  onClose: () => void;
}

/**
 * One widget that can join the bar: its icon, name and short line, and « + ».
 * @param props - `manifest`: the widget; `onAdd`: puts it at the end of the bar.
 * @returns The card, a button.
 */
function AddCard({ manifest, onAdd }: { manifest: WidgetManifest; onAdd: () => void }) {
  return (
    <button type="button" className="berth-drawer-card" aria-label={`Ajouter ${manifest.name}`} onClick={onAdd}>
      <span className="berth-drawer-icon" aria-hidden="true">
        <svg
          viewBox="0 0 24 24"
          width="16"
          height="16"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d={manifest.glyph} />
        </svg>
      </span>
      <span className="berth-drawer-text">
        <span className="berth-drawer-name" title={manifest.name}>
          {manifest.name}
        </span>
        <span className="berth-drawer-hint" title={manifest.barHint}>
          {manifest.barHint}
        </span>
      </span>
      <span className="berth-drawer-plus" aria-hidden="true">
        +
      </span>
    </button>
  );
}

/**
 * The « Modifier la barre » drawer, hung centred under the bar in the panel window: a
 * non-modal `role="dialog"` with its title, its help and « Terminé », then one card per
 * bar widget not in the bar yet, in the order of `manifests`. « + » sends the new list at once and
 * leaves the drawer open; the window follows the card's height as cards come and go.
 * The drawer takes the focus on opening (its first button on a keyboard opening),
 * Tab and Shift+Tab cycle inside it, Escape closes it.
 * @param props - See {@link BarEditDrawerProps}.
 * @returns The drawer.
 */
export function BarEditDrawer({ chosen, manifests, focusFirst, onClose }: BarEditDrawerProps) {
  const drawer = useRef<HTMLDivElement>(null);
  const offered = manifests.filter((manifest) => !chosen.includes(manifest.kind));

  useLayoutEffect(() => {
    const root = drawer.current;
    if (!root) return;
    const first = focusFirst ? root.querySelector<HTMLElement>(PANEL_TAB_STOPS) : null;
    (first ?? root).focus();
    // The opening alone places the focus; later it is the user's.
    // eslint-disable-next-line react-hooks/exhaustive-deps -- runs once, on opening.
  }, []);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
      return;
    }
    cycleTab(event);
  };

  const add = (kind: string) => send("set_bar_widgets", intents.setBarWidgets(toggled(chosen, kind, true)));

  return (
    <div
      ref={drawer}
      className="berth-panel berth-drawer"
      role="dialog"
      aria-label="Modifier la barre"
      tabIndex={-1}
      style={{ width: BAR_EDIT_WIDTH }}
      onKeyDown={onKeyDown}
    >
      <div className="berth-drawer-top">
        <div>
          <div className="berth-drawer-title">Modifier la barre</div>
          <div className="berth-drawer-help">Glissez un widget dans la barre pour le déplacer, × pour le retirer.</div>
        </div>
        <button type="button" className="berth-drawer-done" onClick={onClose}>
          Terminé
        </button>
      </div>
      {offered.length > 0 ? (
        <div className="berth-drawer-grid">
          {offered.map((manifest) => (
            <AddCard key={manifest.kind} manifest={manifest} onAdd={() => add(manifest.kind)} />
          ))}
        </div>
      ) : (
        <div className="berth-drawer-empty">Tous les widgets sont déjà dans la barre.</div>
      )}
    </div>
  );
}
