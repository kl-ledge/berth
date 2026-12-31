import type { ExternalWidget } from "@berth/widgets";
import { useCallback, useEffect, useMemo, useState } from "react";
import { allowFrames } from "../../lib/framePolicy";
import { intents } from "../../lib/ipc";
import type { Snapshot } from "../../lib/snapshot";
import { followProgram } from "../../lib/programData";
import { useNow } from "../../lib/useNow";
import { useSnapshot } from "../../lib/useSnapshot";
import { HOST_ALLOW, HOST_SRC, useHostedFrame } from "../host/useHostedFrame";

const failed = (command: string) => (error: unknown) => console.error(`${command} failed`, error);

/** The widgets whose view runs for the bar, as Rust's `Core::bar_views`, without those that were stopped. */
function viewsOf({ external, settings }: Snapshot): ExternalWidget[] {
  const chosen = new Set<string>(settings.barWidgets);
  return external.filter(
    ({ id, error, bar, allowed }) => chosen.has(id) && error === null && allowed && bar !== null && bar.state.kind !== "stopped",
  );
}

interface BarFrameProps {
  id: string;
  /** The widget, or `undefined` once its view must not run any more. */
  widget: ExternalWidget | undefined;
  /** Whether Rust said that its process was ended. */
  stopped: boolean;
  now: Date;
  onGone: (id: string) => void;
}

/**
 * Follows the data of the program of `widget` while its view may run. That of other files, or of
 * an agreement withdrawn since, is never given again.
 */
function useProgramData(id: string, widget: ExternalWidget | undefined): unknown {
  const revision = widget?.program ? widget.revision : null;
  const [last, setLast] = useState<{ revision: number; data: unknown } | null>(null);
  useEffect(() => {
    if (revision === null) return;
    const { stop } = followProgram(
      id,
      () => intents.externalBarData(id),
      (data) => setLast({ revision, data }),
    );
    return () => {
      stop();
      setLast(null);
    };
  }, [id, revision]);
  return last !== null && last.revision === revision ? last.data : null;
}

/** One widget's host document, until its view is known to be gone. */
function BarFrame({ id, widget, stopped, now, onGone }: BarFrameProps) {
  const [last, setLast] = useState(widget);
  if (widget && widget !== last) setLast(widget);
  const shown = widget ?? last;
  const loaded = { widget: id, revision: shown?.revision ?? 0, attempt: shown?.bar?.attempt ?? 0 };
  const data = useProgramData(id, widget);
  const [started, setStarted] = useState({ life: 0, loaded });
  const { life, frame } = useHostedFrame({
    wanted: widget !== undefined,
    dead: stopped,
    released: widget === undefined,
    version: `${loaded.revision}:${loaded.attempt}`,
    show: shown && { widget: shown, size: "bar", now, data },
    stop: () => intents.externalStopBar(started.loaded).catch(failed("external_stop_bar")),
    onGone: () => onGone(id),
    onSaid: (message) => {
      if (message.type === "line") void intents.externalBarLine({ ...loaded, line: message.line }).catch(failed("external_bar_line"));
      else if (message.type === "bad") void intents.externalBarBad({ ...loaded, why: message.why }).catch(failed("external_bar_bad"));
    },
  });
  // The frame there now may be of an earlier revision or attempt: it stays until it answers or is ended.
  if (started.life !== life.attempt) setStarted({ life: life.attempt, loaded });
  return life.phase === "ended" ? null : <iframe key={life.attempt} ref={frame} title={id} src={HOST_SRC} allow={HOST_ALLOW} />;
}

/**
 * The page of the hidden window that runs the views of the bar (`view=bar-host`): one host document
 * per installed widget of the bar, whatever the screens. Rust makes the window when a widget needs
 * it, and removes it once this page says that no frame is left.
 * @returns The frames, which nobody sees.
 */
export function BarHost() {
  // Before any frame: the host documents are Berth's own pages, and each frames its widget itself.
  useState(() => allowFrames("'self'"));
  const snapshot = useSnapshot();
  const now = useNow();
  const wanted = useMemo(() => (snapshot ? viewsOf(snapshot) : []), [snapshot]);
  /** In the order they came, never the bar's: an iframe that moves in the page loads again. */
  const [held, setHeld] = useState<readonly string[]>([]);
  const missing = wanted.filter(({ id }) => !held.includes(id));
  if (missing.length > 0) setHeld([...held, ...missing.map(({ id }) => id)]);
  const onGone = useCallback((id: string) => setHeld((all) => all.filter((one) => one !== id)), []);

  const idle = snapshot !== null && held.length === 0;
  // Said again at each state: a widget taken out before its frame was made left Rust with a window that no frame's end would close.
  useEffect(() => {
    if (idle) void intents.externalBarIdle().catch(failed("external_bar_idle"));
  }, [idle, snapshot]);

  const isStopped = (id: string) => snapshot?.external.find((widget) => widget.id === id)?.bar?.state.kind === "stopped";
  return held.map((id) => (
    <BarFrame key={id} id={id} widget={wanted.find((widget) => widget.id === id)} stopped={isStopped(id)} now={now} onGone={onGone} />
  ));
}
