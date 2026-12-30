import type { ExternalWidget, WidgetSize } from "@berth/widgets";
import { useCallback, useEffect, useRef, useState } from "react";
import { intents } from "../../lib/ipc";
import type { FrameEvent } from "./frameLife";

/** Unanswered pings, one a second, after which the view is taken for stuck. */
const MISSED_MAX = 5;
/** Messages of a view acted on in a second; one that sends more is not a person's gestures. */
const HEARD_PER_SECOND = 20;
/** The theme's colours, as a view receives them. */
const TOKENS = [
  "--at-ink",
  "--at-ink2",
  "--at-card",
  "--at-raise",
  "--at-well",
  "--at-field",
  "--at-pane",
  "--at-side",
  "--at-bench",
  "--at-wash",
  "--at-line",
  "--at-line2",
  "--at-line3",
  "--at-coral",
  "--at-coral-ink",
  "--at-warning-ink",
] as const;

/** Where Rust serves the files of widget `id`: an address of its own, so a process of its own. */
const originOf = (id: string) => `http://berth-widget.${id}-widget.localhost`;

/**
 * Narrows what this page may frame to widget `id`'s address. The page's own policy allows any
 * `http:` frame, since it is written before any widget is installed: without this, a view
 * could take its frame to a site and give it what it knows. A policy can only be added to, so
 * a page that hosted two widgets would frame neither.
 */
function allowOnly(id: string): void {
  const content = `frame-src ${originOf(id)}`;
  const policies = document.head.querySelectorAll<HTMLMetaElement>('meta[http-equiv="Content-Security-Policy"]');
  if ([...policies].some((meta) => meta.content === content)) return;
  const meta = document.createElement("meta");
  meta.httpEquiv = "Content-Security-Policy";
  meta.content = content;
  document.head.append(meta);
}

/** The theme as this page computes it: the view's page has none of its sheets. */
function tokens(): Record<string, string> {
  const style = getComputedStyle(document.documentElement);
  return Object.fromEntries(TOKENS.map((name) => [name, style.getPropertyValue(name).trim()]));
}

/** Says yes `HEARD_PER_SECOND` times in any second. */
function budget(): () => boolean {
  const heard: number[] = [];
  return () => {
    const now = performance.now();
    if (heard.length === HEARD_PER_SECOND) {
      if (now - (heard[0] ?? 0) < 1000) return false;
      heard.shift();
    }
    heard.push(now);
    return true;
  };
}

/** Sends Rust the gesture `message` announces for tile `id`; Rust checks it against the mouse. */
function passOn(id: number, message: Record<string, unknown>): void {
  const { type, button, over } = message;
  const log = (error: unknown) => console.error(`external ${String(type)} failed`, error);
  if (type === "press" && (button === 0 || button === 1 || button === 2)) void intents.externalPress(id, button).catch(log);
  else if (type === "menu") void intents.externalMenu(id).catch(log);
  else if (type === "hover" && typeof over === "boolean") void intents.externalHover(id, over).catch(log);
}

/** Props of {@link FrameHost}. */
export interface FrameHostProps {
  /** The tile. */
  id: number;
  /** The installed widget. */
  widget: ExternalWidget;
  /** Size the view is drawn at. */
  size: WidgetSize;
  /** The current time, refreshed at every exact minute. */
  now: Date;
  /** Whether the view is shown; hidden, it is only watched. */
  live: boolean;
  /** Told that the view failed, answered a ping, or is stuck. The same function at every render. */
  onEvent: (event: FrameEvent) => void;
}

/**
 * One frame of a view Berth did not write: sandboxed, allowed scripts and nothing else (ADR
 * 0022). Its origin is opaque, so a message is known by its source window, never by its
 * origin; what it says is not trusted either, only counted and passed on to be checked. The
 * other half of the protocol is `src-tauri/frame/frame.js`.
 * @param props - The tile, its widget, and whom to tell of the view's life.
 * @returns The frame, over the whole tile.
 */
export function FrameHost({ id, widget, size, now, live, onEvent }: FrameHostProps) {
  // During the first render: React has made no element of it yet.
  useState(() => allowOnly(widget.id));
  const [mayAct] = useState(budget);
  const frame = useRef<HTMLIFrameElement>(null);
  const missed = useRef(0);
  const ready = useRef(false);
  /** The last state sent, to send only what changed. */
  const drawn = useRef("");
  const draw = useRef<() => void>(() => undefined);

  const post = useCallback((message: object) => frame.current?.contentWindow?.postMessage(message, "*"), []);

  // After every render, and when the theme changes the root without one.
  useEffect(() => {
    draw.current = () => {
      if (!ready.current) return;
      const bare = document.documentElement.hasAttribute("data-bare");
      const message = { type: "render", size, now, settings: widget.values, data: {}, tokens: tokens(), bare };
      const state = JSON.stringify(message);
      if (state === drawn.current) return;
      drawn.current = state;
      post(message);
    };
    draw.current();
  });
  useEffect(() => {
    const observer = new MutationObserver(() => draw.current());
    observer.observe(document.documentElement, { attributes: true });
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const onMessage = (event: MessageEvent<unknown>) => {
      const source = frame.current?.contentWindow;
      if (!source || event.source !== source || typeof event.data !== "object" || event.data === null) return;
      const message = event.data as Record<string, unknown>;
      if (message["type"] === "pong") {
        missed.current = 0;
        onEvent("answered");
      } else if (message["type"] === "failed") {
        onEvent("failed");
        // It may be stuck as well: its answer decides whether its process has to be ended.
        if (live) post({ type: "ping" });
      } else if (live && mayAct()) {
        if (message["type"] === "ready") {
          // A page that loaded itself again has nothing drawn.
          ready.current = true;
          drawn.current = "";
          draw.current();
        } else passOn(id, message);
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, [id, live, mayAct, onEvent, post]);

  useEffect(() => {
    // Counts pings, not time: a PC that slept comes back with one ping missed, not hundreds.
    const timer = setInterval(() => {
      missed.current += 1;
      if (missed.current > MISSED_MAX) onEvent("stuck");
      else post({ type: "ping" });
    }, 1000);
    return () => clearInterval(timer);
  }, [onEvent, post]);

  return (
    <iframe
      ref={frame}
      className="berth-tile-frame"
      title={widget.name}
      sandbox="allow-scripts"
      src={`${originOf(widget.id)}/__berth/frame.html`}
      style={{ visibility: live ? "visible" : "hidden" }}
    />
  );
}
