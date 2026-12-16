import { listen } from "@tauri-apps/api/event";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { intents, type SettingsPage } from "../../lib/ipc";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlass } from "../../lib/useGlass";
import { useSnapshot } from "../../lib/useSnapshot";
import { parseSettingsJump, useTargetHighlight } from "./jump";
import { PageView } from "./PageView";
import { PartList } from "./PartList";
import { searchParts } from "./parts";
import { ScreenPreview } from "./preview/ScreenPreview";
import { TitleBar } from "./TitleBar";
import "./settings.css";
import "./page.css";
import "./controls/controls.css";
import "./controls/picker.css";
import "./pages/pages.css";

/** Event by which Rust switches the open settings window to another page; its payload is `{ page, highlight }` (see `parseSettingsJump`). */
export const SETTINGS_PAGE_EVENT = "berth://settings-page";

/**
 * The view of the settings window: a 1200 × 800 card with radius 14 (the window
 * around it is transparent). The title bar spans the top (brand, search, minimise and close);
 * below it, the left column holds the screen preview, its help line and the part list, and
 * the right pane the current page, which enters again at each change. Typing in the search
 * opens its first hit at once. It wears the « Transparence » glass as the popups do: Rust dresses
 * the window (`popup.rs`), and the card is see-through only while that glass is on
 * (`data-glass`), at DWM's 8 px corner. Starts on `page`; Rust switches it with
 * {@link SETTINGS_PAGE_EVENT} when the window is already open.
 * @param props - `page` of the window's URL, and `highlight` when it opens with the target card lit.
 */
export function SettingsWindow({ page: initial, highlight = false }: { page: SettingsPage; highlight?: boolean | undefined }) {
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.glassPct);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlass(POPUP_GLASS_EVENT, intents.popupGlass);
  const [page, setPage] = useState(initial);
  // The pane is keyed by the lighting too, so that asking again for the same page replays both its entrance and the ring.
  // A plain re-open clears what an earlier lit jump left.
  const { lit, key, light, clear } = useTargetHighlight(highlight);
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
    if (lit) pane.querySelector("[data-target]")?.scrollIntoView({ block: "nearest" });
  }, [page, key, snapshot !== null]); // eslint-disable-line react-hooks/exhaustive-deps -- `lit` only matters when the key moves with it; the page mounts with the snapshot

  // A page chosen by hand (preview, part list, search) is not the one a widget menu asked for: the light goes out.
  const select = (next: SettingsPage) => {
    clear();
    setPage(next);
  };

  const search = (next: string) => {
    setQuery(next);
    const first = searchParts(next)[0];
    if (next.trim() !== "" && first) select(first);
  };

  useEffect(() => {
    const unlisten = listen<unknown>(SETTINGS_PAGE_EVENT, (event) => {
      const jump = parseSettingsJump(event.payload);
      if (!jump) return;
      // A query would hide the page Rust opens from the part list.
      setQuery("");
      setPage(jump.page);
      setOpening((n) => n + 1);
      if (jump.highlight) light();
      else clear();
    });
    return () => void unlisten.then((stop) => stop());
  }, [light, clear]);

  return (
    <div className="berth-settings" data-glass={glass ? "on" : undefined}>
      <TitleBar query={query} onQuery={search} />
      <div className="berth-set-left">
        {snapshot && <ScreenPreview settings={snapshot.settings} page={page} onSelect={select} />}
        <p className="berth-set-help">Cliquez une partie de l&apos;écran pour la régler. L&apos;aperçu suit chaque changement.</p>
        <PartList page={page} query={query} snapshot={snapshot ?? undefined} onSelect={select} />
      </div>
      <main className="berth-set-main" ref={main}>
        <div className="berth-set-pane" key={`${page}:${key}`} data-highlight={lit ? "on" : undefined}>
          <PageView page={page} snapshot={snapshot ?? undefined} opening={opening} />
        </div>
      </main>
    </div>
  );
}
