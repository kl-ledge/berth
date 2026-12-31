import { isWidgetId } from "../../../../lib/manifests";
import type { ExternalWidget, Snapshot } from "../../../../lib/snapshot";
import { externalPage } from "../../jump";
import { useInstaller } from "../useInstaller";
import { tilesOf } from "./tiles";

/**
 * The card about an installed widget: what it may do, its version and author, or why its folder
 * is not a widget, and the button that uninstalls it.
 * @param props - The `widget` and the `snapshot`, whose tiles the question before uninstalling counts.
 */
export function AboutWidget({ widget, snapshot }: { widget: ExternalWidget; snapshot: Snapshot }) {
  const { busy, said, dialog, uninstall } = useInstaller();
  const { version, author, error } = widget;
  return (
    <div className="berth-group">
      {error === null && (
        <div className="berth-row">
          <span className="berth-row-label">Aucun accès</span>
          <span className="berth-row-desc">Ni programme, ni Internet.</span>
        </div>
      )}
      <div className="berth-row berth-wp-line">
        <div>
          {error !== null && <p className="berth-wp-error berth-error">{error}</p>}
          {version !== null && <span className="berth-row-label">Version {version}</span>}
          {author !== null && <span className="berth-row-desc">Par {author}</span>}
          <span className={said.failed ? "berth-xw-said berth-error" : "berth-xw-said"} role="status">
            {said.text}
          </span>
        </div>
        {isWidgetId(widget.id) && (
          <button
            type="button"
            className="berth-small"
            aria-disabled={busy}
            onClick={() => !busy && uninstall(widget, tilesOf(snapshot, externalPage(widget.id)).length)}
          >
            Désinstaller
          </button>
        )}
      </div>
      {dialog}
    </div>
  );
}
