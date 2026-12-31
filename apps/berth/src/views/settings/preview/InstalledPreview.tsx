import { plainName } from "../../../lib/plainName";
import { Tile, type ExternalWidget, type TileSize } from "@berth/widgets";
import {
  createContext,
  use,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
  type ReactNode,
  type RefObject,
} from "react";
import { createPortal } from "react-dom";
import { ACCENT_TOKENS } from "../../../lib/accent";
import { intents } from "../../../lib/ipc";
import { ExternalMessage } from "../../widget/ExternalMessage";
import { firstLife, nextLife } from "../../widget/frameLife";
import { isHeldBack, ProgramCard } from "../../widget/ProgramCard";
import type { LiveData } from "../usePageProgram";
import { parseHostMessage, type HostRoot, type ShowMessage } from "./hostMessages";
import { useFocusGuard } from "./useFocusGuard";
import { useWindowShown } from "./useWindowShown";

/** Said of a widget whose folder is in error, and of a view that failed or is stuck. */
const FAILED = "Ce widget a rencontré une erreur.";
/** Said of a view that took the focus. */
const TOOK_FOCUS = "Cet aperçu a voulu prendre le clavier.";

/** What a page asks to preview, in the element that keeps its place. */
interface Shown {
  widget: ExternalWidget;
  size: TileSize;
  now: Date;
  /** The scale it is drawn at. */
  zoom: number;
  /** The page's element the frame lies over; `null` once the page is left. */
  slot: HTMLElement | null;
  /** The element of the scaled tile's size: the frame is measured on it, outside the scale. */
  box?: HTMLElement | null;
  /** Leads to the question « Autoriser… ». */
  onAllow: () => void;
}

/** What {@link InstalledPreview} asks of {@link Previews}. */
interface PreviewsApi {
  show: (shown: Shown) => void;
  /** The page that owned `slot` is gone. */
  leave: (id: string, slot: HTMLElement) => void;
}

const PreviewsContext = createContext<PreviewsApi | null>(null);

/** The look of the settings page, for the host document. */
function rootLook(): HostRoot {
  const root = document.documentElement;
  const accent = ACCENT_TOKENS.map((name) => [name, root.style.getPropertyValue(name)] as const).filter(([, color]) => color !== "");
  return { theme: root.dataset.theme === "dark" ? "dark" : "light", accent: Object.fromEntries(accent) };
}

/** Where `slot` is in `layer`, by layout alone: the page's entrance moves it by a transform, which a rectangle would count. */
function placeIn(layer: HTMLElement | null, slot: HTMLElement): { left: number; top: number } {
  let [left, top] = [0, 0];
  for (let at: HTMLElement | null = slot; at && at !== layer; at = at.offsetParent as HTMLElement | null) {
    left += at.offsetLeft + (at === slot ? 0 : at.clientLeft);
    top += at.offsetTop + (at === slot ? 0 : at.clientTop);
  }
  return { left, top };
}

interface PreviewFrameProps {
  shown: Shown;
  /** Whether the settings window is on screen: hidden, it keeps no view running. */
  visible: boolean;
  /** The last data of the widget's program; `null` for none. */
  data: unknown;
  layer: RefObject<HTMLElement | null>;
  onGone: (id: string) => void;
}

/** One widget's preview: its host document, from the first page that shows it until its view is known to be gone. */
function PreviewFrame({ shown, visible, data, layer, onGone }: PreviewFrameProps) {
  const { widget, size, now, zoom, slot, box, onAllow } = shown;
  const broken = widget.error !== null;
  const held = isHeldBack(widget);
  const wanted = slot !== null && visible && !broken && !held;
  const [life, tell] = useReducer(nextLife, !wanted, firstLife);
  const { phase, attempt } = life;
  const frame = useRef<HTMLIFrameElement>(null);
  /** Whether the host document of this attempt asked what to show: before that it started no view. */
  const greeted = useRef(false);
  /** The last message sent, to send only what changed. */
  const drawn = useRef("");

  // Every way out is the same: the frame waits, hidden, until its view answered or was ended.
  const last = useRef({ wanted, revision: widget.revision });
  useLayoutEffect(() => {
    const { revision } = widget;
    const before = last.current;
    if (before.wanted === wanted && before.revision === revision) return;
    last.current = { wanted, revision };
    if (wanted) tell("reload");
    else if (before.wanted) tell("drop");
  }, [wanted, widget]);
  useLayoutEffect(() => {
    greeted.current = false;
    drawn.current = "";
  }, [attempt]);
  useLayoutEffect(() => {
    if ((phase === "failed" || phase === "checking") && !greeted.current) tell("answered");
  }, [phase]);
  /** The attempt whose view took the focus last. */
  const [thief, setThief] = useState<number | null>(null);
  // The guard gives the focus back, but a key may have reached the view: it is let go at once.
  useFocusGuard(frame, () => {
    setThief(attempt);
    tell("stole");
  });
  const gone = phase === "ended" && slot === null;
  useEffect(() => {
    if (gone) onGone(widget.id);
  }, [gone, widget.id, onGone]);

  const send = useRef<() => void>(() => undefined);
  useLayoutEffect(() => {
    send.current = () => {
      if (!greeted.current || phase === "ended") return;
      const message: ShowMessage = { type: "show", widget, size, now, data, phase, root: rootLook() };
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
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, []);

  const stopping = phase === "stopping";
  useEffect(() => {
    if (!stopping) return;
    void intents
      .externalStopPreview(widget.id)
      .catch((error: unknown) => console.error("external_stop_preview failed", error))
      .then(() => tell("stopped"));
  }, [stopping, widget.id]);

  // Anything above the preview may change height; the last place is kept once the page is left.
  const [place, setPlace] = useState({ left: 0, top: 0, width: 0, height: 0 });
  useLayoutEffect(() => {
    if (!slot || !box) return;
    const measure = () =>
      setPlace((old) => {
        const { left, top } = placeIn(layer.current, box);
        // Inside the tile's border. The slot's own sizes are those before the scale.
        const edge = slot.offsetParent?.clientLeft ?? 0;
        const next = { left: left + edge * zoom, top: top + edge * zoom, width: slot.offsetWidth, height: slot.offsetHeight };
        return old.left === next.left && old.top === next.top && old.width === next.width && old.height === next.height ? old : next;
      });
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(measure);
    observer.observe(slot);
    if (layer.current) observer.observe(layer.current);
    return () => observer.disconnect();
  }, [slot, box, zoom, layer]);

  const live = wanted && (phase === "live" || phase === "checking");
  // While a new frame is on its way, the old one's end is not an error to show.
  const failed = slot !== null && !held && (broken || (!live && !life.again));
  return (
    <>
      {phase !== "ended" && (
        <iframe
          key={attempt}
          ref={frame}
          className="berth-xw-host"
          src="/index.html?view=preview-host"
          inert
          // Inherited by the view's own frame. `inert` keeps the person's gestures from it, not the focus it asks for.
          allow="focus-without-user-activation 'none'"
          tabIndex={-1}
          style={{ ...place, transform: zoom === 1 ? undefined : `scale(${zoom})`, visibility: live ? "visible" : "hidden" }}
        />
      )}
      {held &&
        slot &&
        createPortal(
          <ProgramCard
            widget={widget}
            onAllow={onAllow}
            onRestart={() => void intents.externalRestart(widget.id).catch((error: unknown) => console.error("external_restart failed", error))}
          />,
          slot,
        )}
      {failed &&
        createPortal(
          <ExternalMessage
            name={widget.name}
            text={!broken && thief === attempt ? TOOK_FOCUS : FAILED}
            action="Recharger"
            onAction={() => !broken && tell("reload")}
          />,
          slot,
        )}
    </>
  );
}

/**
 * Holds the previews of the installed widgets for the whole settings window, whatever page it
 * shows: a page that goes would take its frame with it, and a stuck view could no longer be found
 * to be ended (ADR 0022). The frames lie over the places {@link InstalledPreview} keeps in the
 * pages, and scroll with them.
 * @param props - `children`, the pages, and `live`, the data of the program of the widget whose page is open.
 * @returns The pages, with the previews over them.
 */
export function Previews({ children, live = null }: { children: ReactNode; live?: LiveData | null }) {
  const layer = useRef<HTMLDivElement>(null);
  const visible = useWindowShown();
  const [held, setHeld] = useState<readonly Shown[]>([]);
  const api = useMemo<PreviewsApi>(
    () => ({
      show: (shown) =>
        setHeld((all) =>
          all.some(({ widget }) => widget.id === shown.widget.id)
            ? all.map((old) => (old.widget.id === shown.widget.id ? shown : old))
            : [...all, shown],
        ),
      leave: (id, slot) => setHeld((all) => all.map((old) => (old.widget.id === id && old.slot === slot ? { ...old, slot: null } : old))),
    }),
    [],
  );
  const onGone = useCallback((id: string) => setHeld((all) => all.filter(({ widget, slot }) => widget.id !== id || slot !== null)), []);
  return (
    <div className="berth-previews" ref={layer}>
      <PreviewsContext value={api}>{children}</PreviewsContext>
      {held.map((shown) => (
        <PreviewFrame
          key={shown.widget.id}
          shown={shown}
          visible={visible}
          data={live?.widget === shown.widget.id ? live.data : null}
          layer={layer}
          onGone={onGone}
        />
      ))}
    </div>
  );
}

/** Props of {@link InstalledPreview}. */
export interface InstalledPreviewProps {
  /** The installed widget, or its folder in error. */
  widget: ExternalWidget;
  /** The size drawn. */
  size: TileSize;
  /** The current time, refreshed at every exact minute. */
  now: Date;
  /** The scale to draw the tile at. */
  zoom?: number;
  /** Leads to the question « Autoriser… », for a widget that waits for it. */
  onAllow?: () => void;
}

const nothing = () => undefined;

/**
 * An installed widget as its tile would show it, on a page of the settings. It is looked at only:
 * no gesture and no key reaches it. This keeps the place; {@link Previews} holds the frame.
 * @param props - The widget, the size, the time and the scale.
 * @returns The card.
 */
export function InstalledPreview({ widget, size, now, zoom = 1, onAllow = nothing }: InstalledPreviewProps) {
  const previews = use(PreviewsContext);
  if (!previews) throw new Error("InstalledPreview needs a Previews around it");
  const slot = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const { id } = widget;
  useLayoutEffect(() => {
    if (slot.current) previews.show({ widget, size, now, zoom, slot: slot.current, box: box.current, onAllow });
  }, [previews, widget, size, now, zoom, onAllow]);
  useLayoutEffect(() => {
    const kept = slot.current;
    return () => {
      if (kept) previews.leave(id, kept);
    };
  }, [previews, id]);
  return (
    <div role="group" aria-label={`Aperçu de ${plainName(widget.name)}`} ref={box}>
      <div className="berth-wp-zoom" style={{ zoom }}>
        <Tile size={size}>
          <div className="berth-xw-slot" ref={slot} />
        </Tile>
      </div>
    </div>
  );
}
