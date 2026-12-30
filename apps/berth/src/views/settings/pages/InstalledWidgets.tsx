import { BOX } from "../../../lib/manifests";
import type { ExternalWidget } from "../../../lib/snapshot";
import { externalSection } from "../jump";

/** Brings the section of widget `id` to the top of the pane, its first control focused. */
function goTo(id: string): void {
  const section = document.querySelector(`[data-section="${externalSection(id)}"]`);
  section?.scrollIntoView({ block: "start" });
  section?.querySelector<HTMLElement>("input, select, button")?.focus({ preventScroll: true });
}

/** One installed widget: its icon, name, version and author (or why it is not a widget), then its buttons. */
function InstalledRow({ widget }: { widget: ExternalWidget }) {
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
      </span>
    </div>
  );
}

/**
 * The card « Widgets installés » of the Widgets page: the widgets made by others, those that
 * could not be read included.
 * @param props - `widgets`, the snapshot's `external`.
 */
export function InstalledWidgets({ widgets }: { widgets: readonly ExternalWidget[] }) {
  return (
    <div className="berth-group">
      <div className="berth-row">
        <span className="berth-row-label">Widgets installés</span>
        <span className="berth-row-desc">Faits par d’autres que Berth. Un dossier par widget.</span>
      </div>
      {widgets.length === 0 ? (
        <div className="berth-row">
          <p className="berth-caption">Aucun widget installé.</p>
        </div>
      ) : (
        widgets.map((widget) => <InstalledRow key={widget.id} widget={widget} />)
      )}
    </div>
  );
}
