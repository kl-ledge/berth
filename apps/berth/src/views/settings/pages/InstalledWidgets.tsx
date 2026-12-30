import { useEffect, useEffectEvent, useRef } from "react";
import { BOX, externalIn, isWidgetId } from "../../../lib/manifests";
import type { ExternalWidget, TileView } from "../../../lib/snapshot";
import { externalSection } from "../jump";
import { useInstaller } from "./useInstaller";

/** Brings the section of widget `id` to the top of the pane, its first control focused. */
function goTo(id: string): void {
  const section = document.querySelector(`[data-section="${externalSection(id)}"]`);
  section?.scrollIntoView({ block: "start" });
  section?.querySelector<HTMLElement>("input, select, button")?.focus({ preventScroll: true });
}

/** One installed widget: its icon, name, version and author (or why it is not a widget), then its buttons. */
function InstalledRow({ widget, busy, onUninstall }: { widget: ExternalWidget; busy: boolean; onUninstall: () => void }) {
  const line = widget.error ?? [widget.version, widget.author].filter(Boolean).join(" · ");
  return (
    <div className="berth-row berth-xw">
      <span className="berth-xw-chip">
        <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24">
          <path d={widget.icon ?? BOX} />
        </svg>
      </span>
      <span className="berth-xw-text">
        <span className="berth-row-label">{widget.name}</span>
        {line && <span className={widget.error === null ? "berth-row-desc" : "berth-row-desc berth-error"}>{line}</span>}
      </span>
      <span className="berth-xw-acts">
        {widget.settings.length > 0 && (
          <button type="button" className="berth-small" aria-label={`Réglages de ${widget.name}`} onClick={() => goTo(widget.id)}>
            Réglages
          </button>
        )}
        {isWidgetId(widget.id) && (
          <button
            type="button"
            className="berth-small"
            aria-label={`Désinstaller ${widget.name}`}
            aria-disabled={busy}
            onClick={() => !busy && onUninstall()}
          >
            Désinstaller
          </button>
        )}
      </span>
    </div>
  );
}

/**
 * The card « Widgets installés » of the Widgets page: the widgets made by others, those that
 * could not be read included, and the buttons that install and remove them.
 * @param props - `widgets`, the snapshot's `external`; `tiles`, the snapshot's; `install`, which counts the jumps that asked to install a widget:
 * each brings the card into view and asks for a file.
 */
export function InstalledWidgets({
  widgets,
  tiles = [],
  install = 0,
}: {
  widgets: readonly ExternalWidget[];
  tiles?: readonly TileView[];
  install?: number;
}) {
  const card = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const focusButton = () => button.current?.focus({ preventScroll: true });
  const { busy, said, dialog, pick, uninstall, openFolder, removals } = useInstaller();
  /** The tiles that show `widget`; those of a kind of Berth's own are not a folder's. */
  const shownBy = (widget: ExternalWidget) =>
    externalIn({ external: [widget] }, widget.id) ? tiles.filter((tile) => tile.kind === widget.id).length : 0;

  const asked = useEffectEvent(() => {
    card.current?.scrollIntoView({ block: "start" });
    focusButton();
    pick();
  });
  useEffect(() => {
    if (install > 0) asked();
  }, [install]);

  // The dialog gave the focus back to a row that goes with its widget.
  useEffect(() => {
    if (removals > 0) focusButton();
  }, [removals]);

  return (
    <div ref={card} className="berth-group berth-installed">
      <div className="berth-row">
        <span className="berth-row-label">Widgets installés</span>
        <span className="berth-row-desc">Faits par d’autres que Berth. Un dossier par widget.</span>
      </div>
      {widgets.length === 0 ? (
        <div className="berth-row">
          <p className="berth-caption">Aucun widget installé.</p>
        </div>
      ) : (
        widgets.map((widget) => <InstalledRow key={widget.id} widget={widget} busy={busy} onUninstall={() => uninstall(widget, shownBy(widget))} />)
      )}
      <div className="berth-row berth-xw-foot">
        <button ref={button} type="button" className="berth-accent-button" aria-disabled={busy} onClick={pick}>
          Installer un widget…
        </button>
        <button type="button" className="berth-button" aria-disabled={busy} onClick={openFolder}>
          Ouvrir le dossier
        </button>
        <span className={said.failed ? "berth-xw-said berth-error" : "berth-xw-said"} role="status">
          {said.text}
        </span>
      </div>
      {dialog}
    </div>
  );
}
