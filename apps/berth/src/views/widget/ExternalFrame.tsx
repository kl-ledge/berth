import { Tile, type ExternalWidget, type TileSize } from "@berth/widgets";
import { useEffect, useReducer, useRef, useState } from "react";
import { intents } from "../../lib/ipc";
import { followProgram } from "../../lib/programData";
import { ExternalMessage } from "./ExternalMessage";
import { FrameHost } from "./FrameHost";
import { firstLife, nextLife } from "./frameLife";
import { isHeldBack, ProgramCard } from "./ProgramCard";

/** Said of a widget whose folder is in error, and of a view that failed or is stuck. */
const FAILED = "Ce widget a rencontré une erreur.";

/** The last data of the program of this tile's widget, while the person allows it to run. */
function useTileData(widget: ExternalWidget): unknown {
  const [data, setData] = useState<unknown>(null);
  const { id } = widget;
  const runs = widget.allowed && widget.program !== null;
  useEffect(() => {
    if (!runs) return;
    const { stop } = followProgram(id, intents.externalData, setData);
    return () => {
      stop();
      setData(null);
    };
  }, [id, runs]);
  return data;
}

/** Props of {@link ExternalFrame}. */
export interface ExternalFrameProps {
  /** The tile. */
  id: number;
  /** The installed widget, or its folder in error. */
  widget: ExternalWidget;
  /** Size of the tile, which the core chose among those the widget allows. */
  size: TileSize;
  /** The current time, refreshed at every exact minute. */
  now: Date;
}

/**
 * The tile of an external widget: its view in a frame ({@link FrameHost}), or the error card
 * once it failed or stopped answering, or while its folder is in error. No frame is loaded without
 * the person's agreement, nor once the widget's program gave up: {@link ProgramCard} says so. A frame is replaced or
 * dropped only once its view answered or its process was ended: a new one would start in a
 * stuck process, which could no longer be found. Only « Recharger » and a new revision of the
 * widget's files load it again, so that a view that hangs at each load does not come back by
 * itself.
 * @param props - The tile and its widget.
 * @returns The card.
 */
export function ExternalFrame({ id, widget, size, now }: ExternalFrameProps) {
  const broken = widget.error !== null;
  const held = isHeldBack(widget);
  const off = broken || held;
  const [life, tell] = useReducer(nextLife, off, firstLife);
  const data = useTileData(widget);

  const last = useRef({ revision: widget.revision, off });
  useEffect(() => {
    const { revision } = widget;
    if (last.current.revision === revision && last.current.off === off) return;
    last.current = { revision, off };
    tell(off ? "drop" : "reload");
  }, [widget, off]);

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

  // The card is right at once, before the frame knows of it.
  const shown = !off && (life.phase === "live" || life.phase === "checking");
  // Berth reads a folder in error again by itself, every two seconds: the button adds nothing.
  const reload = () => {
    if (!broken) tell("reload");
  };
  const allow = () =>
    void intents.openSettings("widgets", { target: { allow: widget.id } }).catch((error: unknown) => console.error("open_settings failed", error));
  const restart = () => void intents.externalRestartTile().catch((error: unknown) => console.error("external_restart_tile failed", error));
  return (
    <Tile size={size}>
      {life.phase !== "ended" && (
        <FrameHost key={life.attempt} id={id} widget={widget} size={size} now={now} data={data} phase={life.phase} onEvent={tell} />
      )}
      {held && <ProgramCard widget={widget} onAllow={allow} onRestart={restart} />}
      {!held && !shown && <ExternalMessage name={widget.name} text={FAILED} action="Recharger" onAction={reload} />}
    </Tile>
  );
}
