import { plainName } from "../../lib/plainName";
import { cellsOf, tileDimensions, widgetSizeOf, type ExternalWidget, type TileSize } from "@berth/widgets";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { allowFrames } from "../../lib/framePolicy";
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

/**
 * Where Rust serves the files of an installed widget: an address of its own, so a process of its own.
 * @param id - The widget.
 * @returns The origin.
 */
export const originOf = (id: string) => `http://berth-widget.${id}-widget.localhost`;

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

/** What a program answered, or the French line saying why it did not. */
type Answer = { result: unknown } | { error: string };

/** Asks the program of the tile's widget for `name`. Neither the payload nor the answer is ever logged. */
async function askProgram(name: string, payload: unknown): Promise<Answer> {
  try {
    return { result: await intents.externalAction(name, payload ?? null) };
  } catch (error) {
    return { error: typeof error === "string" ? error : "La demande a échoué." };
  }
}

/** Props of {@link FrameHost}. */
export interface FrameHostProps {
  /** The tile, or `null` in a preview, which passes no gesture on. */
  id: number | null;
  /** The installed widget. */
  widget: ExternalWidget;
  /** Size of the tile. */
  size: TileSize;
  /** The current time, refreshed at every exact minute. */
  now: Date;
  /** The last data of the widget's program; `null` for none. */
  data?: unknown;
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
export function FrameHost({ id, widget, size, now, data = null, phase, onEvent }: FrameHostProps) {
  // During the first render: React has made no element of it yet.
  useState(() => allowFrames(originOf(widget.id)));
  const [mayAct] = useState(budget);
  const frame = useRef<HTMLIFrameElement>(null);
  /** The pings sent, each with its number, and the last one answered. */
  const asked = useRef(0);
  const answered = useRef(0);
  /** The first ping of the phase or revision: an answer to an older one says nothing of the view since. */
  const since = useRef(0);
  /** Whether the frame was ever ready. Never taken back: a view that loads its page again gets no more time. */
  const ready = useRef(false);
  /** Counts the pages the frame loaded: an answer goes to the page that asked, since each numbers from 1. */
  const pages = useRef(0);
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
      const message = { type: "render", ...placeOf(size), now, settings: widget.given, data: data ?? {}, tokens: tokens(), ...look() };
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

  const program = widget.program !== null;
  const answer = useCallback(
    async ({ n, name, payload }: Record<string, unknown>, allowed: boolean) => {
      if (typeof n !== "number" || typeof name !== "string") return;
      const page = pages.current;
      const refusal =
        id === null
          ? "Un aperçu ne demande rien au programme."
          : !program
            ? "Ce widget n’a pas de programme."
            : allowed
              ? null
              : "Ce widget envoie trop de demandes.";
      const said = refusal === null ? await askProgram(name, payload) : { error: refusal };
      // A frame that was replaced is no longer there to post to.
      if (pages.current === page) post({ type: "reply", n, ...said });
    },
    [id, program, post],
  );

  // Listens from the commit that adds the frame: its first `ready` comes once.
  useLayoutEffect(() => {
    const onMessage = (event: MessageEvent<unknown>) => {
      const source = frame.current?.contentWindow;
      if (!source || event.source !== source || typeof event.data !== "object" || event.data === null) return;
      const message = event.data as Record<string, unknown>;
      if (message["type"] === "ready") pages.current += 1;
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
      } else if (message["type"] === "send") {
        // A view whose files changed is about to go: the program that would answer is not its own.
        if (phase === "live") void answer(message, mayAct());
      } else if (shown && mayAct()) {
        if (message["type"] === "ready") {
          // A page that loaded itself again has nothing drawn.
          drawn.current = "";
          draw.current();
        } else if (id !== null) passOn(id, message);
      }
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, [id, widget.id, mounted, phase, shown, mayAct, onEvent, answer]);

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
      title={plainName(widget.name)}
      sandbox="allow-scripts"
      src={`${originOf(widget.id)}/`}
      style={{ visibility: shown ? "visible" : "hidden" }}
    />
  );
}
