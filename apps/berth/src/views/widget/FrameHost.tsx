import { cellsOf, tileDimensions, widgetSizeOf, type ExternalWidget, type TileSize } from "@berth/widgets";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { intents } from "../../lib/ipc";
import type { FrameEvent, FrameLife } from "./frameLife";

/** Unanswered pings, one a second, after which a view that was ready is taken for stuck. */
const MISSED_MAX = 5;
/**
 * Seconds a frame has to be ready. Rust hands over its files on the main thread, which at logon
 * also makes every window: slow is not stuck. The view's own code runs only after `ready`.
 */
const LOAD_MAX = 30;
/** Milliseconds after which a frame that gets ready is logged as slow. */
const SLOW_MS = 3000;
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
  "--info",
  "--success",
  "--warning",
] as const;

/** What a tile's border and padding take of each side, twice (`#tile` in frame.css). */
const EDGES = 2 * (1 + 14);

/** A tile's size as its view receives it: the old name that fits, the cells, and the pixels of its content at 100 %. */
function placeOf(size: TileSize) {
  const { width, height } = tileDimensions(size);
  return { size: widgetSizeOf(size), ...cellsOf(size), width: width - EDGES, height: height - EDGES };
}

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

/** How the tile is drawn: its transparency (0 to 100), whether it is « Sans fond », and the theme. `frame.js` fades the view by them. */
function look() {
  const root = document.documentElement;
  const transparency = Math.round(Number(root.style.getPropertyValue("--t")) * 100);
  return { transparency, bare: root.hasAttribute("data-bare"), theme: root.dataset.theme === "dark" ? "dark" : "light" };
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
  /** Size of the tile. */
  size: TileSize;
  /** The current time, refreshed at every exact minute. */
  now: Date;
  /** Where the view is in its life; hidden, it is only watched. */
  phase: FrameLife["phase"];
  /** Told that the view failed, answered a ping sent in this phase, or is stuck. The same function at every render. */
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
export function FrameHost({ id, widget, size, now, phase, onEvent }: FrameHostProps) {
  // During the first render: React has made no element of it yet.
  useState(() => allowOnly(widget.id));
  const [mayAct] = useState(budget);
  const frame = useRef<HTMLIFrameElement>(null);
  /** The pings sent, each with its number, and the last one answered. */
  const asked = useRef(0);
  const answered = useRef(0);
  /** The first ping of the phase or revision: an answer to an older one says nothing of the view since. */
  const since = useRef(0);
  /** Whether the frame was ever ready. Never taken back: a view that loads its page again gets no more time. */
  const ready = useRef(false);
  const [mounted] = useState(() => performance.now());
  /** The last state sent, to send only what changed. */
  const drawn = useRef("");
  const draw = useRef<() => void>(() => undefined);

  const post = useCallback((message: object) => frame.current?.contentWindow?.postMessage(message, "*"), []);

  const ping = useCallback(() => {
    asked.current += 1;
    post({ type: "ping", n: asked.current });
  }, [post]);
  const shown = phase === "live" || phase === "checking";

  // After every render, and when the theme changes the root without one.
  useEffect(() => {
    draw.current = () => {
      // A folder in error has no settings to give.
      if (!ready.current || !shown || widget.error !== null) return;
      const message = { type: "render", ...placeOf(size), now, settings: widget.values, data: {}, tokens: tokens(), ...look() };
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

  // Listens from the commit that adds the frame: its first `ready` comes once.
  useLayoutEffect(() => {
    const onMessage = (event: MessageEvent<unknown>) => {
      const source = frame.current?.contentWindow;
      if (!source || event.source !== source || typeof event.data !== "object" || event.data === null) return;
      const message = event.data as Record<string, unknown>;
      if (message["type"] === "pong") {
        const n = message["n"];
        // A number never sent is forged.
        if (typeof n !== "number" || !Number.isInteger(n) || n <= answered.current || n > asked.current) return;
        answered.current = n;
        if (n >= since.current) onEvent("answered");
      } else if (message["type"] === "ready" && !ready.current) {
        // Comes before the view's code runs, so it is `frame.js` that says it. Any later one may be forged.
        ready.current = true;
        const took = performance.now() - mounted;
        if (took > SLOW_MS) console.warn(`external widget ${widget.id} was ready after ${(took / 1000).toFixed(1)} s`);
        draw.current();
      } else if (message["type"] === "failed") {
        onEvent("failed");
      } else if (shown && mayAct()) {
        if (message["type"] === "ready") {
          // A page that loaded itself again has nothing drawn.
          drawn.current = "";
          draw.current();
        } else passOn(id, message);
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, [id, widget.id, mounted, shown, mayAct, onEvent]);

  // Before the answer to an older ping can come in, and again for each new revision.
  useLayoutEffect(() => {
    // Asked at once: its answer decides whether its process has to be ended.
    if (phase !== "checking" && phase !== "failed") return;
    // Nothing was asked of a frame that still loads: the first answer it gives will do.
    if (!ready.current) return;
    since.current = asked.current + 1;
    ping();
  }, [phase, widget.revision, ping]);

  useEffect(() => {
    // Counts ticks, not time: a PC that slept comes back with one ping missed, not hundreds.
    let loading = 0;
    const timer = setInterval(() => {
      if (!ready.current) {
        loading += 1;
        if (loading >= LOAD_MAX) onEvent("stuck");
      } else if (asked.current - answered.current >= MISSED_MAX) onEvent("stuck");
      else ping();
    }, 1000);
    return () => clearInterval(timer);
  }, [onEvent, ping]);

  return (
    <iframe
      ref={frame}
      className="berth-tile-frame"
      title={widget.name}
      sandbox="allow-scripts"
      src={`${originOf(widget.id)}/`}
      style={{ visibility: shown ? "visible" : "hidden" }}
    />
  );
}
