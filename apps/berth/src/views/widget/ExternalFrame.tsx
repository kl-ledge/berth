import { Tile, type ExternalWidget, type WidgetSize } from "@berth/widgets";
import { useEffect, useReducer, useRef } from "react";
import { intents } from "../../lib/ipc";
import { ExternalMessage } from "./ExternalMessage";
import { FrameHost } from "./FrameHost";
import { FIRST_LIFE, nextLife } from "./frameLife";

/** Said of a widget whose folder cannot be read, and of a view that failed or is stuck. */
const FAILED = "Ce widget a rencontré une erreur.";

/** Props of {@link ExternalFrame}. */
export interface ExternalFrameProps {
  /** The tile. */
  id: number;
  /** The installed widget, whose folder is not in error. */
  widget: ExternalWidget;
  /** Size of the tile. */
  size: WidgetSize;
  /** The current time, refreshed at every exact minute. */
  now: Date;
}

/**
 * The tile of an external widget: its view in a frame ({@link FrameHost}), or the error card
 * once it failed or stopped answering. Only « Recharger » and a new revision of the widget's
 * files load it again, so that a view that hangs at each load does not come back by itself.
 * @param props - The tile and its widget.
 * @returns The card.
 */
export function ExternalFrame({ id, widget, size, now }: ExternalFrameProps) {
  const [life, tell] = useReducer(nextLife, FIRST_LIFE);

  const revision = useRef(widget.revision);
  useEffect(() => {
    if (revision.current === widget.revision) return;
    revision.current = widget.revision;
    tell("reload");
  }, [widget.revision]);

  const stopping = life.phase === "stopping";
  useEffect(() => {
    if (!stopping) return;
    // It can no longer say that the pointer left: the size pill would stay.
    void intents.externalHover(id, false).catch((error: unknown) => console.error("external_hover failed", error));
    void intents
      .externalStop(id)
      .catch((error: unknown) => console.error("external_stop failed", error))
      .then(() => tell("stopped"));
  }, [id, stopping]);

  const live = life.phase === "live";
  return (
    <Tile size={size}>
      {life.phase !== "ended" && <FrameHost key={life.attempt} id={id} widget={widget} size={size} now={now} live={live} onEvent={tell} />}
      {!live && <ExternalMessage name={widget.name} text={FAILED} action="Recharger" onAction={() => tell("reload")} />}
    </Tile>
  );
}

/**
 * The tile of a widget whose folder is in error, under the folder's name.
 * @param props - `widget`, the entry in error, and the `size` of the tile.
 * @returns The card.
 */
export function BrokenTile({ widget, size }: { widget: ExternalWidget; size: WidgetSize }) {
  // Berth reads the folder again by itself, every two seconds: the button has nothing to add.
  return (
    <Tile size={size}>
      <ExternalMessage name={widget.name} text={FAILED} action="Recharger" onAction={() => undefined} />
    </Tile>
  );
}
