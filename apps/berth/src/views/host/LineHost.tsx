import type { ExternalWidget } from "@berth/widgets";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { allowFrames } from "../../lib/framePolicy";
import { plainName } from "../../lib/plainName";
import { originOf } from "../widget/FrameHost";
import type { FrameEvent, FrameLife } from "../widget/frameLife";
import { BAD_LINES, type BadLine } from "./hostMessages";

/** Seconds a view has to answer, its promise included. */
const ANSWER_MAX = 5;
/** Seconds a frame has to be ready, as a tile's (`FrameHost`). */
const LOAD_MAX = 30;
/** Milliseconds between two calls, at least. */
const PACE_MS = 1000;
/** Most bytes of a line, as on the Rust side, which would refuse it after it crossed two processes. */
const MAX_BYTES = 16 * 1024;

/** What a view gave: its line, still to be checked by Rust, or why there is none. */
export type Said = { type: "line"; line: unknown } | { type: "bad"; why: BadLine };

/** Reads the text `frame.js` made of the line. */
function read(json: string): Said {
  if (json.length > MAX_BYTES || new TextEncoder().encode(json).length > MAX_BYTES) return { type: "bad", why: "tooLarge" };
  try {
    return { type: "line", line: JSON.parse(json) as unknown };
  } catch {
    return { type: "bad", why: "threw" };
  }
}

/** Props of {@link LineHost}. */
export interface LineHostProps {
  /** The installed widget. */
  widget: ExternalWidget;
  /** The current time, refreshed at every exact minute. */
  now: Date;
  /** The last data of the widget's program; `null` for none. */
  data: unknown;
  /** Where the view is in its life. */
  phase: FrameLife["phase"];
  /** Told that the view failed, answered a ping sent in this phase, or is stuck. */
  onEvent: (event: FrameEvent) => void;
  /** Told what the view gave. */
  onSaid: (said: Said) => void;
}

/**
 * One frame that runs a view's `bar`, and never draws: `FrameHost`'s counterpart for the top bar,
 * with the same distrust. The function is called at the start, then when the minute, a setting or
 * the data changes, one call at a time and one a second at most. Nothing beats in between: a view
 * that froze is seen at the next call.
 * @param props - See {@link LineHostProps}.
 * @returns The frame, which shows nothing.
 */
export function LineHost({ widget, now, data, phase, onEvent, onSaid }: LineHostProps) {
  // During the first render: React has made no element of it yet.
  useState(() => allowFrames(originOf(widget.id)));
  const frame = useRef<HTMLIFrameElement>(null);
  const ready = useRef(false);
  /** The numbers of the last call and ping sent, and of those waited for, 0 for none. */
  const sent = useRef(0);
  const called = useRef(0);
  const pinged = useRef(0);
  const calledAt = useRef(-Infinity);
  /** The state of the last call, to call only for another. */
  const given = useRef("");
  /** Ticks since what is waited for was sent. */
  const waited = useRef(0);
  const timer = useRef<ReturnType<typeof setInterval>>(undefined);
  const step = useRef<() => void>(() => undefined);
  const post = useCallback((message: object) => frame.current?.contentWindow?.postMessage(message, "*"), []);

  const over = phase === "stopping" || phase === "ended";
  // After every render, at each tick and after each answer: sends what is due, and ticks only while something is waited for.
  useLayoutEffect(() => {
    step.current = () => {
      const state = JSON.stringify([now, widget.given, data]);
      const due = ready.current && phase === "live" && widget.error === null && state !== given.current;
      if (due && called.current === 0 && performance.now() - calledAt.current >= PACE_MS) {
        given.current = state;
        calledAt.current = performance.now();
        called.current = sent.current += 1;
        post({ type: "bar", n: called.current, now, settings: widget.given, data: data ?? {} });
      }
      // Counts ticks, not time: a PC that slept comes back with one missed, not hundreds.
      const waits = !over && (!ready.current || due || called.current !== 0 || pinged.current !== 0);
      if (!waits) {
        clearInterval(timer.current);
        timer.current = undefined;
      } else
        timer.current ??= setInterval(() => {
          if (!ready.current || called.current !== 0 || pinged.current !== 0) waited.current += 1;
          if (waited.current >= (ready.current ? ANSWER_MAX : LOAD_MAX)) {
            waited.current = 0;
            onEvent("stuck");
          }
          step.current();
        }, 1000);
    };
    step.current();
  });
  useEffect(
    () => () => {
      clearInterval(timer.current);
      timer.current = undefined;
    },
    [],
  );

  const ping = useCallback(() => {
    waited.current = 0;
    pinged.current = sent.current += 1;
    post({ type: "ping", n: pinged.current });
    step.current();
  }, [post]);

  // Listens from the commit that adds the frame: its first `ready` comes once.
  useLayoutEffect(() => {
    const onMessage = (event: MessageEvent<unknown>) => {
      const source = frame.current?.contentWindow;
      if (!source || event.source !== source || typeof event.data !== "object" || event.data === null) return;
      const { type, n, json, why } = event.data as Record<string, unknown>;
      if (type === "ready") {
        // A page that loaded itself again lost the call it had. It gets no more time to answer.
        if (!ready.current) waited.current = 0;
        ready.current = true;
        called.current = 0;
        given.current = "";
        if (phase === "live") step.current();
        else ping();
      } else if (type === "failed") {
        if (phase === "live") onSaid({ type: "bad", why: "threw" });
        onEvent("failed");
      } else if (type === "pong" && pinged.current !== 0 && n === pinged.current) {
        pinged.current = 0;
        waited.current = 0;
        onEvent("answered");
      } else if (called.current !== 0 && n === called.current) {
        const reason = BAD_LINES.find((known) => known === why);
        const said: Said | null = type === "line" && typeof json === "string" ? read(json) : type === "bad" && reason ? { type, why: reason } : null;
        if (!said) return;
        called.current = 0;
        waited.current = 0;
        if (phase === "live") onSaid(said);
        step.current();
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, [phase, onEvent, onSaid, ping]);

  // Asked at once: its answer decides whether its process has to be ended. A frame that still loads is asked once it is ready.
  useLayoutEffect(() => {
    if ((phase === "checking" || phase === "failed") && ready.current) ping();
  }, [phase, ping]);

  return <iframe ref={frame} title={plainName(widget.name)} sandbox="allow-scripts" src={`${originOf(widget.id)}/`} />;
}
