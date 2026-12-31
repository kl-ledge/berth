import { listen } from "@tauri-apps/api/event";
import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties, type MouseEvent } from "react";
import { intents, type PreviewContent, type PreviewShot, type PreviewWindow as WindowItem } from "../../lib/ipc";
import { useImages } from "../../lib/useImages";
import { glassRadius, POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlass } from "../../lib/useGlass";
import { useRootMotion } from "../../lib/motion";
import { usePopupMotion } from "../../lib/popupMotion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { useSnapshot } from "../../lib/useSnapshot";
import { send } from "../bar/send";
import "../bar/bar.css";
import "./preview.css";

/** Event by which Rust sends the panel's view a new content; its payload is a {@link PreviewContent}. */
export const PREVIEW_EVENT = "berth://preview";

/** Whether `value` has the shape of a {@link PreviewContent}; what Rust sends is data, not trusted. */
function isPreviewContent(value: unknown): value is PreviewContent {
  if (typeof value !== "object" || value === null) return false;
  const content = value as Partial<PreviewContent>;
  return (
    typeof content.opening === "number" &&
    typeof content.session === "number" &&
    typeof content.name === "string" &&
    typeof content.maxHeight === "number" &&
    typeof content.layout === "object" &&
    content.layout !== null &&
    Array.isArray(content.windows)
  );
}

/** The cross that closes a window. */
function Cross() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
      <path d="M6 6l12 12M18 6L6 18" />
    </svg>
  );
}

/** A press moves no focus: the panel never takes it from the window the user works in. */
const keepFocus = (event: MouseEvent) => event.preventDefault();

/** The title line: the mark of the window in front, then the title on one line. */
function Title({ window }: { window: WindowItem }) {
  return (
    <>
      {window.current && <span className="berth-preview-front" />}
      <span className="berth-preview-title">{window.title}</span>
    </>
  );
}

/**
 * The picture's box: Windows draws the live image over it, so it holds nothing. It keeps
 * the source's ratio inside a 16:10 area, which DWM's stretch needs; without a source it
 * shows the app's icon on a plain background.
 */
function Shot({ window, icon }: { window: WindowItem; icon: string | null | undefined }) {
  const { source } = window;
  if (!source) {
    return <span className="berth-preview-shot berth-preview-none">{icon ? <img src={icon} alt="" draggable={false} /> : null}</span>;
  }
  const wide = source.width / source.height >= 1.6;
  const image: CSSProperties = { aspectRatio: `${source.width} / ${source.height}` };
  return (
    <span className="berth-preview-shot">
      <span className="berth-preview-image" data-fit={wide ? "width" : "height"} data-shot={window.id} style={image} />
    </span>
  );
}

/**
 * The view of the dock's preview panel: one card per window of the app under the pointer
 * (a picture, the title, a cross), or a list of titles. Rust owns the opening, the window
 * and the pictures: Windows paints each live picture over the rectangle this view reports,
 * so nothing here stands over a picture. Rust opens the window hidden; the view listens
 * for contents, reads the current one, draws it, and, in a layout effect, tells Rust the
 * card's size and the pictures' rectangles for that opening. Rust shows the panel then.
 * Nothing takes the focus. The card wears the snapshot's surface; under glass it is
 * see-through only while Rust reports the window's glass on ({@link POPUP_GLASS_EVENT}).
 * A new opening is measured untransformed (phase `before`), so the pictures land on their
 * boxes; once shown the card fades in, its window cards rising one after the other, and
 * it sinks back toward the dock when it leaves ({@link usePopupMotion}). A content of the
 * same hover (`session`) with other windows is measured as it stands and does not enter
 * again: no blink, no cascade (`data-refreshed`). The card under the pointer is told to
 * Rust, which shows that window at its real size meanwhile (ADR 0023).
 * @returns The panel of the latest content.
 */
export function PreviewWindow() {
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.worn.windows);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(POPUP_GLASS_EVENT, intents.popupGlass);
  const [content, setContent] = useState<PreviewContent | null>(null);
  const panel = useRef<HTMLDivElement>(null);
  // The opening Rust was last told about: a content sent again under it reports nothing.
  const reported = useRef<number | null>(null);
  // The hover of the content on screen: a new one enters, a refreshed one stays where it is.
  const session = useRef<number | null>(null);
  const [refreshed, setRefreshed] = useState(false);
  const images = useImages([content?.iconId ?? null], intents.dockIcon, "dock_icon");
  const motion = usePopupMotion("rise", panel);
  const { reset } = motion;

  useEffect(() => {
    let live = true;
    const unlisten = listen<unknown>(PREVIEW_EVENT, (event) => {
      if (!live || !isPreviewContent(event.payload)) return;
      const next = event.payload;
      if (next.session !== session.current) {
        // A new hover is measured untransformed before it enters.
        session.current = next.session;
        reset();
        setRefreshed(false);
      } else if (next.opening !== reported.current) {
        // The same hover with other windows: measured as it stands, its cards do not rise again.
        setRefreshed(true);
      }
      setContent(next);
    });
    // Read once the listener stands: a content sent before it would be lost.
    void unlisten
      .then(() => intents.previewContent())
      .then(
        (first) => {
          // An event that came meanwhile is newer.
          if (!live || !isPreviewContent(first) || session.current !== null) return;
          session.current = first.session;
          setContent(first);
        },
        (error: unknown) => console.error("preview_content failed", error),
      );
    return () => {
      live = false;
      void unlisten.then((stop) => stop());
    };
  }, [reset]);

  const { listening } = motion;
  useLayoutEffect(() => {
    const card = panel.current;
    if (!content || !card || !listening || reported.current === content.opening) return;
    reported.current = content.opening;
    const box = card.getBoundingClientRect();
    const shots: PreviewShot[] = Array.from(card.querySelectorAll<HTMLElement>("[data-shot]"), (element) => {
      const { x, y, width, height } = element.getBoundingClientRect();
      return { id: Number(element.dataset.shot), x, y, width, height };
    });
    const size = { width: Math.ceil(box.width), height: Math.ceil(box.height) };
    send("preview_ready", intents.previewReady(content.opening, size, shots));
  }, [content, listening]);

  if (!content) return null;
  const list = content.layout.kind === "list";
  const style = { maxHeight: `${content.maxHeight}px`, "--glass-radius": glassRadius(100) } as CSSProperties;
  const icon = content.iconId === null ? null : images.get(content.iconId);

  return (
    <div {...motion.frameProps}>
      <div
        ref={panel}
        className="berth-panel berth-preview"
        data-layout={content.layout.kind}
        data-glass={glass ? "on" : undefined}
        data-refreshed={refreshed ? "true" : undefined}
        role="group"
        aria-label={`Fenêtres de ${content.name}`}
        style={style}
      >
        {content.windows.map((window, index) => (
          <div
            key={window.id}
            className="berth-preview-card"
            style={{ ...(content.layout.kind === "cards" ? { width: `${content.layout.width}px` } : {}), "--i": index } as CSSProperties}
            onPointerEnter={() => send("preview_peek", intents.previewPeek(window.id))}
            onPointerLeave={() => send("preview_peek", intents.previewPeek(null))}
          >
            <button
              type="button"
              className="berth-preview-pick"
              tabIndex={-1}
              aria-current={window.current ? "true" : undefined}
              onMouseDown={keepFocus}
              onClick={() => send("preview_activate", intents.previewActivate(window.id))}
            >
              {list ? (
                <Title window={window} />
              ) : (
                <>
                  <span className="berth-preview-head">
                    <Title window={window} />
                  </span>
                  <Shot window={window} icon={icon} />
                </>
              )}
            </button>
            <button
              type="button"
              className="berth-preview-x"
              tabIndex={-1}
              aria-label={`Fermer ${window.title}`}
              onMouseDown={keepFocus}
              onClick={() => send("preview_close_window", intents.previewCloseWindow(window.id))}
            >
              <Cross />
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
