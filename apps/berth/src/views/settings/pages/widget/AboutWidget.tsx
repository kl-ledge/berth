import { plainName, plainVersion } from "../../../../lib/plainName";
import { useEffect, useRef } from "react";
import { isWidgetId } from "../../../../lib/manifests";
import type { ExternalWidget, Snapshot } from "../../../../lib/snapshot";
import { externalPage } from "../../jump";
import type { Installer } from "../useInstaller";
import { ProgramRows } from "./ProgramRows";
import { tilesOf } from "./tiles";

/**
 * The card about an installed widget: what it may do, its version and author, or why its folder
 * is not a widget, and the button that uninstalls it.
 * @param props - The `widget` and the `snapshot`, whose tiles the question before uninstalling counts,
 * and the page's `installer`.
 */
export function AboutWidget({ widget, snapshot, installer }: { widget: ExternalWidget; snapshot: Snapshot; installer: Installer }) {
  const { busy, said, uninstall } = installer;
  // The preview's « Autoriser… » is far above the line that answers it.
  const line = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (said.failed) line.current?.scrollIntoView({ block: "nearest" });
  }, [said]);
  const { author, error } = widget;
  const version = plainVersion(widget.version);
  return (
    <div className="berth-group">
      {error === null && <ProgramRows widget={widget} installer={installer} />}
      <div className="berth-row berth-wp-line">
        <div>
          {error !== null && <p className="berth-wp-error berth-error">{error}</p>}
          {version !== null && <span className="berth-row-label">Version {version}</span>}
          {author !== null && <span className="berth-row-desc">Par {plainName(author)}</span>}
          <span ref={line} className={said.failed ? "berth-xw-said berth-error" : "berth-xw-said"} role="status">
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
    </div>
  );
}
