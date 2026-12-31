import { listen } from "@tauri-apps/api/event";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { allowFrames } from "../../lib/framePolicy";
import { intents, type SettingsPage } from "../../lib/ipc";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlassAnswer } from "../../lib/useGlass";
import { useSnapshot } from "../../lib/useSnapshot";
import { useWindowReady } from "../../lib/useWindowReady";
import { externalSection, parseSettingsJump, resolvePage, useTargetHighlight } from "./jump";
import { PageView } from "./PageView";
import { PartList } from "./PartList";
import { searchExternal, searchParts } from "./parts";
import { Previews } from "./preview/InstalledPreview";
import { ScreenPreview } from "./preview/ScreenPreview";
import { TitleBar } from "./TitleBar";
import { useMaximized } from "./useMaximized";
import "./settings.css";
import "./page.css";
import "./controls/controls.css";
import "./controls/picker.css";
import "./pages/pages.css";
import "./pages/external.css";

/** Event by which Rust switches the open settings window to another page; its payload is `{ page, highlight, target? }` (see `parseSettingsJump`). */
export const SETTINGS_PAGE_EVENT = "berth://settings-page";

/** Where the window is: {@link resolvePage}'s answer, and how many jumps in a row asked to install a widget. */
type Place = ReturnType<typeof resolvePage> & { install: number };

/**
 * The view of the settings window: a card with radius 14 (the window around it is
 * transparent), 1200 × 800 at first; the user resizes it, and maximized it fills the screen,
 * square (`data-maximized`). The title bar spans the top (brand, search, minimise, maximise and close);
 * below it, the left column holds the screen preview, its help line and the part list, and
 * the right pane the current page, which enters again at each change. Typing in the search
 * opens its first hit at once. It wears the « Transparence » glass as the popups do: Rust dresses
 * the window (`popup.rs`), and the card is see-through only while that glass is on
 * (`data-glass`), at DWM's 8 px corner. Starts on `page`; the page a
 * person asks for comes only by {@link SETTINGS_PAGE_EVENT}, at the first opening too: the window
 * is created hidden, and says it is ready once it listens.
 * @param props - `page` of the window's URL.
 */
export function SettingsWindow({ page: initial }: { page: SettingsPage }) {
  // Before any preview: its host document is one of Berth's own pages, and frames the widget itself.
  useState(() => allowFrames("'self'"));
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.worn.windows);
  useRootMotion(snapshot?.settings.motion);
  const maximized = useMaximized();
  const glass = useGlassAnswer(POPUP_GLASS_EVENT, intents.popupGlass);
  // A widget's own page id is a section of Widgets: it shows that page and scrolls to the section.
  // `install` counts the jumps in a row that asked to install a widget: each asks for a file, and coming back to the page does not.
  const [place, setPlace] = useState<Place>(() => ({ ...resolvePage(initial), install: 0 }));
  const { page, section, install } = place;
  // The pane is keyed by the lighting too, so that asking again for the same page replays both its entrance and the ring.
  // A plain re-open clears what an earlier lit jump left.
  const { lit, key, light, clear } = useTargetHighlight();
  // Counts the openings on a page, so that About starts over, its credits folded: the
  // window is only hidden between two of them.
  const [opening, setOpening] = useState(0);
  const [query, setQuery] = useState("");
  const main = useRef<HTMLElement>(null);

  // The pane is the same element for every page: back to the top at each change, and a lit jump scrolls its target card in.
  useLayoutEffect(() => {
    const pane = main.current;
    if (!pane) return;
    pane.scrollTop = 0;
    // A widget's section comes into view: kept as it is when lit (its card rings), brought to the top otherwise.
    if (section) pane.querySelector(`[data-section="${section}"]`)?.scrollIntoView({ block: lit ? "nearest" : "start" });
  }, [page, section, key, snapshot !== null]); // eslint-disable-line react-hooks/exhaustive-deps -- `lit` only matters when the key moves with it; the page mounts with the snapshot

  // A page chosen by hand (preview, part list, search) is not the one a widget menu asked for: the light goes out.
  const select = (next: SettingsPage) => {
    clear();
    setPlace({ ...resolvePage(next), install: 0 });
  };

  const search = (next: string) => {
    setQuery(next);
    if (next.trim() === "") return;
    const first = searchParts(next)[0];
    if (first) return select(first);
    // Then the installed widgets, whose sections only their names find.
    const widget = searchExternal(next, snapshot?.external ?? [])[0];
    if (widget === undefined) return;
    clear();
    setPlace({ page: "widgets", section: externalSection(widget), install: 0 });
  };

  const [listening, setListening] = useState(false);
  useEffect(() => {
    const unlisten = listen<unknown>(SETTINGS_PAGE_EVENT, (event) => {
      const jump = parseSettingsJump(event.payload);
      if (!jump) return;
      // A query would hide the page Rust opens from the part list.
      setQuery("");
      setPlace((last) => ({ ...resolvePage(jump.page, jump.target), install: jump.target === "install" ? last.install + 1 : 0 }));
      setOpening((n) => n + 1);
      if (jump.highlight) light();
      else clear();
    });
    void unlisten.then(() => setListening(true));
    return () => void unlisten.then((stop) => stop());
  }, [light, clear]);
  useWindowReady(snapshot !== null && glass !== null, listening);

  return (
    <div className="berth-settings" data-glass={glass ? "on" : undefined} data-maximized={maximized ? "on" : undefined}>
      <TitleBar maximized={maximized} query={query} onQuery={search} />
      <div className="berth-set-left">
        {snapshot && <ScreenPreview settings={snapshot.settings} page={page} onSelect={select} />}
        <p className="berth-set-help">Cliquez une partie de l&apos;écran pour la régler. L&apos;aperçu suit chaque changement.</p>
        <PartList page={page} query={query} snapshot={snapshot ?? undefined} onSelect={select} />
      </div>
      <main className="berth-set-main" ref={main}>
        <Previews>
          <div className="berth-set-pane" key={`${page}:${section ?? ""}:${key}`} data-highlight={lit ? "on" : undefined}>
            <PageView page={page} section={section} install={install} snapshot={snapshot ?? undefined} opening={opening} />
          </div>
        </Previews>
      </main>
    </div>
  );
}
