import { useId } from "react";
import type { Snapshot } from "../../../../lib/snapshot";
import { externalId } from "../../jump";
import { shownBarKinds } from "../../summaries";
import { tilesOf } from "./tiles";

/** Where a widget is shown: « 2 tuiles · dans la barre ». */
function whereShown(snapshot: Snapshot, widget: string): string {
  const count = tilesOf(snapshot, widget).length;
  const tiles = count === 0 ? "" : count === 1 ? "1 tuile" : `${count} tuiles`;
  if (!shownBarKinds(snapshot).includes(externalId(widget) ?? widget)) return tiles || "Pas affiché";
  return tiles ? `${tiles} · dans la barre` : "Dans la barre";
}

/** Props of {@link WidgetRow}. */
export interface WidgetRowProps {
  /** The name of the widget's page (see `externalPage`). */
  widget: string;
  /** The widget's name. */
  name: string;
  /** Its icon, an SVG path on a 24 × 24 box. */
  icon: string;
  /** Why its folder is not a widget, if so. */
  error?: string | null;
  /** Whether it waits for the person's agreement. */
  waits?: boolean;
  /** The state, which says where the widget is shown. */
  snapshot: Snapshot;
  /** Opens the widget's page. */
  onOpen: (widget: string) => void;
}

/**
 * A row of the widget list: one button, which opens the widget's page.
 * @param props - See {@link WidgetRowProps}.
 */
export function WidgetRow({ widget, name, icon, error = null, waits = false, snapshot, onOpen }: WidgetRowProps) {
  const id = useId();
  return (
    <button
      type="button"
      className="berth-row berth-lw"
      data-widget={widget}
      aria-labelledby={`${id}-name`}
      aria-describedby={`${id}-state`}
      onClick={() => onOpen(widget)}
    >
      <span className="berth-xw-chip">
        <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24">
          <path d={icon} />
        </svg>
      </span>
      <span className="berth-xw-text">
        <span id={`${id}-name`} className="berth-row-label">
          {name}
        </span>
        {error !== null && (
          <span id={`${id}-state`} className="berth-row-desc berth-error">
            {error}
          </span>
        )}
      </span>
      {error === null && (
        <span id={`${id}-state`} className="berth-row-desc berth-lw-where">
          {whereShown(snapshot, widget)}
          {waits && (
            <>
              {" · "}
              <span className="berth-warn">attend votre accord</span>
            </>
          )}
        </span>
      )}
      <svg className="berth-chev" aria-hidden="true" viewBox="0 0 24 24">
        <path d="M9 5l7 7-7 7" />
      </svg>
    </button>
  );
}
