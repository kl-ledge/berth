import { renderSize, Tile, type ExternalWidget, type WidgetSize } from "@berth/widgets";
import { useEffect, useReducer, useRef } from "react";
import { intents } from "../../lib/ipc";
import { ExternalMessage } from "./ExternalMessage";
import { FrameHost } from "./FrameHost";
import { firstLife, nextLife } from "./frameLife";

/** Said of a widget whose folder is in error, and of a view that failed or is stuck. */
const FAILED = "Ce widget a rencontré une erreur.";

/** Props of {@link ExternalFrame}. */
export interface ExternalFrameProps {
  /** The tile. */
  id: number;
  /** The installed widget, or its folder in error. */
  widget: ExternalWidget;
  /** Size of the tile: the card's, whatever the widget declares. */
  size: WidgetSize;
  /** The current time, refreshed at every exact minute. */
  now: Date;
}

/**
 * The tile of an external widget: its view in a frame ({@link FrameHost}), or the error card
 * once it failed or stopped answering, or while its folder is in error. A frame is replaced or
 * dropped only once its view answered or its process was ended: a new one would start in a
 * stuck process, which could no longer be found. Only « Recharger » and a new revision of the
 * widget's files load it again, so that a view that hangs at each load does not come back by
 * itself.
 * @param props - The tile and its widget.
 * @returns The card.
 */
export function ExternalFrame({ id, widget, size, now }: ExternalFrameProps) {
  const [life, tell] = useReducer(nextLife, widget.error !== null, firstLife);
  const broken = widget.error !== null;

  const last = useRef({ revision: widget.revision, broken });
  useEffect(() => {
    const { revision } = widget;
    if (last.current.revision === revision && last.current.broken === broken) return;
    last.current = { revision, broken };
    tell(broken ? "drop" : "reload");
  }, [widget, broken]);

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

  // The card of a folder in error is right at once, before the frame knows of it.
  const shown = !broken && (life.phase === "live" || life.phase === "checking");
  const drawn = renderSize(widget.sizes, size);
  // Berth reads a folder in error again by itself, every two seconds: the button adds nothing.
  const reload = () => {
    if (!broken) tell("reload");
  };
  return (
    // The window has the tile's size: a card drawn at another could have its button out of sight.
    <Tile size={shown ? drawn : size}>
      {life.phase !== "ended" && <FrameHost key={life.attempt} id={id} widget={widget} size={drawn} now={now} phase={life.phase} onEvent={tell} />}
      {!shown && <ExternalMessage name={widget.name} text={FAILED} action="Recharger" onAction={reload} />}
    </Tile>
  );
}
