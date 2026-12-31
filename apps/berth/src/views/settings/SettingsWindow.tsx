import { listen } from "@tauri-apps/api/event";
import { plainName } from "../../lib/plainName";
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
import { externalId, parseSettingsJump, resolvePage, useTargetHighlight } from "./jump";
import { PageView } from "./PageView";
import { PartList } from "./PartList";
import { searchParts, searchWidgets } from "./parts";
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
import { LiveContext } from "./pages/ExternalSettings";
import { usePageProgram } from "./usePageProgram";

/** Event by which Rust switches the open settings window to another page; its payload is `{ page, highlight, target? }` (see `parseSettingsJump`). */
export const SETTINGS_PAGE_EVENT = "berth://settings-page";

/** How the window came to where it is, when the focus has to follow: a row opened a widget's page, the way back from one (`top` is where the list was, if a row had opened it), or its widget went while it was open. */
type Way = { by: "row" } | { by: "back"; from: string; top: number | undefined } | { by: "gone"; name: string };

/** Where the window is: {@link resolvePage}'s answer, how many jumps in a row asked to install a widget or to allow this one, and the way there. */
type Place = ReturnType<typeof resolvePage> & { install: number; allow?: number; way?: Way | undefined };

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
  // A widget's own page id is a page under Widgets, as an installed widget's.
  // `install` counts the jumps in a row that asked to install a widget: each asks for a file, and coming back to the page does not.
  const [place, setPlace] = useState<Place>(() => ({ ...resolvePage(initial), install: 0 }));
  const { page, widget, install, allow = 0, way } = place;
  // The pane is keyed by the lighting too, so that asking again for the same page replays both its entrance and the ring.
  // A plain re-open clears what an earlier lit jump left.
  const { lit, key, light, clear } = useTargetHighlight();
  // Counts the openings on a page, so that About starts over, its credits folded: the
  // window is only hidden between two of them.
  const [opening, setOpening] = useState(0);
  const [query, setQuery] = useState("");
  const main = useRef<HTMLElement>(null);
  /** Where the list of widgets was scrolled when a row was opened. */
  const listTop = useRef(0);

  // The pane is the same element for every page: back to the top at each change, and a lit jump scrolls its target card in.
  useLayoutEffect(() => {
    const pane = main.current;
    if (!pane) return;
    pane.scrollTop = (way?.by === "back" && way.top) || 0;
    if (widget && lit) pane.querySelector('[data-section="settings"]')?.scrollIntoView({ block: "nearest" });
    // The element that had the focus went with its page.
    if (way?.by === "row") pane.querySelector<HTMLElement>(".berth-wp-back")?.focus({ preventScroll: true });
    if (way?.by === "back") {
      const rows = [...pane.querySelectorAll<HTMLElement>("[data-widget]")];
      rows.find((row) => row.dataset["widget"] === way.from)?.focus({ preventScroll: way.top !== undefined });
    }
    if (way?.by === "gone") pane.querySelector<HTMLElement>("[data-install]")?.focus();
  }, [page, widget, key, snapshot !== null]); // eslint-disable-line react-hooks/exhaustive-deps -- `lit` only matters when the key moves with it; the page mounts with the snapshot

  // The widget of the open page may go, uninstalled or its folder deleted: back to the list, which says so
  // if the page was seen. A jump to a widget that is not there only opens the list.
  const seen = useRef<{ widget: string; name: string } | null>(null);
  useLayoutEffect(() => {
    if (!snapshot || widget === undefined) return;
    const id = externalId(widget);
    if (id === undefined) return;
    const found = snapshot.external.find((one) => one.id === id);
    if (found) {
      seen.current = { widget, name: found.name };
      return;
    }
    const known = seen.current?.widget === widget ? seen.current : null;
    setPlace({ page: "widgets", widget: undefined, install: 0, way: known ? { by: "gone", name: known.name } : undefined });
  }, [snapshot, widget]);

  const openId = widget === undefined ? undefined : externalId(widget);
  const opened = snapshot?.external.find(({ id }) => id === openId);
  // Without an agreement, or a program, there is nothing to run for the page.
  const { data, live } = usePageProgram(opened?.allowed && opened.program !== null ? openId : undefined, opened?.revision);

  const goToWidget = (next: string | undefined) => {
    clear();
    if (next !== undefined) listTop.current = main.current?.scrollTop ?? 0;
    const from: Way = next === undefined ? { by: "back", from: widget ?? "", top: way?.by === "row" ? listTop.current : undefined } : { by: "row" };
    setPlace({ page: "widgets", widget: next, install: 0, way: from });
  };

  // A page chosen by hand (preview, part list, search) is not the one a widget menu asked for: the light goes out.
  const select = (next: SettingsPage) => {
    clear();
    setPlace({ ...resolvePage(next), install: 0 });
  };

  const search = (next: string) => {
    setQuery(next);
    if (next.trim() === "") return;
    const first = searchParts(next)[0];
    // Then the widgets, by their names.
    const named = first ? undefined : searchWidgets(next, snapshot?.external ?? [])[0];
    if (!first && named === undefined) return;
    const found = first ? resolvePage(first) : { page: "widgets" as const, widget: named };
    // Typing on for the same page changes nothing.
    if (found.page === page && found.widget === widget) return;
    setPlace({ ...found, install: 0 });
    if (found.widget === undefined) clear();
    else light();
  };

  const [listening, setListening] = useState(false);
  useEffect(() => {
    const unlisten = listen<unknown>(SETTINGS_PAGE_EVENT, (event) => {
      const jump = parseSettingsJump(event.payload);
      if (!jump) return;
      // A query would hide the page Rust opens from the part list.
      setQuery("");
      setPlace((last) => ({
        ...resolvePage(jump.page, jump.target),
        install: jump.target === "install" ? last.install + 1 : 0,
        allow: typeof jump.target === "object" && "allow" in jump.target ? (last.allow ?? 0) + 1 : 0,
      }));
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
        {snapshot && <ScreenPreview snapshot={snapshot} page={page} onSelect={select} />}
        <p className="berth-set-help">Cliquez une partie de l&apos;écran pour la régler. L&apos;aperçu suit chaque changement.</p>
        <PartList page={page} query={query} snapshot={snapshot ?? undefined} onSelect={select} />
      </div>
      <main className="berth-set-main" ref={main}>
        <Previews live={data}>
          <LiveContext value={live}>
            <div className="berth-set-pane" key={`${page}:${widget ?? ""}:${key}`} data-highlight={lit ? "on" : undefined}>
              <PageView
                page={page}
                widget={widget}
                lit={lit}
                install={install}
                allow={allow}
                said={way?.by === "gone" ? `« ${plainName(way.name)} » est désinstallé.` : undefined}
                snapshot={snapshot ?? undefined}
                opening={opening}
                onWidget={goToWidget}
              />
            </div>
          </LiveContext>
        </Previews>
      </main>
    </div>
  );
}
