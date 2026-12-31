import { useEffect, useLayoutEffect, useReducer, useRef, type RefObject } from "react";
import { ACCENT_TOKENS } from "../../lib/accent";
import { firstLife, nextLife, type FrameEvent, type FrameLife } from "../widget/frameLife";
import { parseHostMessage, type HostMessage, type HostRoot, type ShowMessage } from "./hostMessages";

/** Where a host document is loaded from: a page of Berth, which frames one widget's view. */
export const HOST_SRC = "/index.html?view=preview-host";

/**
 * What a host document's frame may do, inherited by the view's own: it never takes the focus by
 * itself. `inert` keeps the person's gestures from a frame, not the focus that its page asks for.
 */
export const HOST_ALLOW = "focus-without-user-activation 'none'";

/** The look of this page, for the host document. */
function rootLook(): HostRoot {
  const root = document.documentElement;
  const accent = ACCENT_TOKENS.map((name) => [name, root.style.getPropertyValue(name)] as const).filter(([, color]) => color !== "");
  return { theme: root.dataset.theme === "dark" ? "dark" : "light", accent: Object.fromEntries(accent) };
}

/** What a page asks of {@link useHostedFrame}. */
export interface Hosted {
  /** Whether the view must run now. */
  wanted: boolean;
  /** Whether the view's process is known to be gone, when it is not `wanted`: its frame then goes at once. */
  dead?: boolean;
  /** Whether nobody waits for the view any more: `onGone` is told once its frame is gone. */
  released: boolean;
  /** Changes when the view must be loaded anew. */
  version: string | number;
  /** What to draw. */
  show: Omit<ShowMessage, "type" | "phase" | "root"> | undefined;
  /** Has the process of the stuck view ended, while its frame is still in the page. */
  stop: () => Promise<void>;
  /** The view is known to be gone, and is not wanted. */
  onGone: () => void;
  /** Told what else the host document says, while the view is live. */
  onSaid?: (message: HostMessage) => void;
}

/**
 * The life of a host document and of the view it frames. Every way out is the same: the frame
 * waits, hidden, until its view answered or was ended; a frame removed earlier would leave a
 * stuck process that nothing could find any more (ADR 0022).
 * @param hosted - See {@link Hosted}.
 * @returns The life, what tells it an event, and the ref of the frame, which must be there unless the life has `ended`, keyed by its attempt.
 */
export function useHostedFrame(hosted: Hosted): { life: FrameLife; tell: (event: FrameEvent) => void; frame: RefObject<HTMLIFrameElement | null> } {
  const { wanted, dead = false, released, version, show } = hosted;
  const [life, tell] = useReducer(nextLife, !wanted, firstLife);
  const { phase, attempt } = life;
  const frame = useRef<HTMLIFrameElement>(null);
  /** Whether the host document of this attempt asked what to show: before that it started no view. */
  const greeted = useRef(false);
  /** The last message sent, to send only what changed. */
  const drawn = useRef("");
  const latest = useRef({ ...hosted, phase });
  useLayoutEffect(() => {
    latest.current = { ...hosted, phase };
  });

  const last = useRef({ wanted, version });
  useLayoutEffect(() => {
    const before = last.current;
    if (before.wanted === wanted && before.version === version) return;
    last.current = { wanted, version };
    if (wanted) tell("reload");
    else if (before.wanted) tell("drop");
  }, [wanted, version]);
  const over = dead && !wanted;
  useLayoutEffect(() => {
    if (over) tell("dead");
  }, [over]);
  useLayoutEffect(() => {
    greeted.current = false;
    drawn.current = "";
  }, [attempt]);
  useLayoutEffect(() => {
    if ((phase === "failed" || phase === "checking") && !greeted.current) tell("answered");
  }, [phase]);
  const gone = phase === "ended" && released;
  useEffect(() => {
    if (gone) latest.current.onGone();
  }, [gone]);

  const send = useRef<() => void>(() => undefined);
  useLayoutEffect(() => {
    send.current = () => {
      if (!greeted.current || phase === "ended" || !show) return;
      const message: ShowMessage = { type: "show", ...show, phase, root: rootLook() };
      const state = JSON.stringify(message);
      if (state === drawn.current) return;
      drawn.current = state;
      frame.current?.contentWindow?.postMessage(message, window.location.origin);
    };
    send.current();
  });
  useEffect(() => {
    const observer = new MutationObserver(() => send.current());
    observer.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme", "style"] });
    return () => observer.disconnect();
  }, []);

  // Listens from the commit that adds the frame: its `hello` comes once.
  useLayoutEffect(() => {
    const onMessage = (event: MessageEvent<unknown>) => {
      const source = frame.current?.contentWindow;
      if (!source || event.source !== source || event.origin !== window.location.origin) return;
      const message = parseHostMessage(event.data);
      if (message?.type === "hello") {
        greeted.current = true;
        drawn.current = "";
        send.current();
      } else if (message?.type === "life") tell(message.event);
      else if (message && latest.current.phase === "live") latest.current.onSaid?.(message);
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, []);

  const stopping = phase === "stopping";
  useEffect(() => {
    if (stopping) void latest.current.stop().then(() => tell("stopped"));
  }, [stopping]);

  return { life, tell, frame };
}
