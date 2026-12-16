import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { intents, type SettingsPage } from "../../lib/ipc";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useGlass } from "../../lib/useGlass";
import { useSnapshot } from "../../lib/useSnapshot";
import { About } from "./pages/About";
import { Aircraft } from "./pages/Aircraft";
import { Appearance } from "./pages/Appearance";
import { Dock } from "./pages/Dock";
import { General } from "./pages/General";
import { Lol } from "./pages/Lol";
import { TopBar } from "./pages/TopBar";
import { Weather } from "./pages/Weather";
import { Windows } from "./pages/Windows";
import { Widgets } from "./pages/Widgets";
import { send } from "./pages/send";
import { parseSettingsJump, useTargetHighlight } from "./jump";
import { Sidebar } from "./Sidebar";
import "./settings.css";
import "./controls/controls.css";
import "./controls/picker.css";
import "./pages/pages.css";

/** Event by which Rust switches the open settings window to another page; its payload is `{ page, highlight }` (see `parseSettingsJump`). */
export const SETTINGS_PAGE_EVENT = "berth://settings-page";

/**
 * The view of the settings window: a 780 × 500 card with radius 16 (the window
 * around it is transparent), the sidebar, the current page and a close cross
 * that hides the window. It wears the « Transparence » glass as the popups do: Rust dresses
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
  // Counts the openings on a page, so that About starts over, its credits folded: the
  // window is only hidden between two of them.
  // Only stored here: the target card reads it. A plain re-open clears what an earlier lit jump left.
  const target = useTargetHighlight(highlight);
  const { light, clear } = target;
  const [opening, setOpening] = useState(0);

  useEffect(() => {
    const unlisten = listen<unknown>(SETTINGS_PAGE_EVENT, (event) => {
      const jump = parseSettingsJump(event.payload);
      if (!jump) return;
      setPage(jump.page);
      setOpening((n) => n + 1);
      if (jump.highlight) light();
      else clear();
    });
    return () => void unlisten.then((stop) => stop());
  }, [light, clear]);

  const settings = snapshot?.settings;
  return (
    <div className="berth-settings" data-glass={glass ? "on" : undefined}>
      <Sidebar page={page} onSelect={setPage} />
      <main className="berth-set-main">
        <button
          type="button"
          className="berth-set-close"
          aria-label="Fermer les réglages"
          onClick={() => send("close_settings", intents.closeSettings())}
        >
          <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24">
            <path d="M5 5l14 14M19 5L5 19" />
          </svg>
        </button>
        {settings && page === "appearance" && (
          <Appearance settings={settings} accent={snapshot?.appearance.accent} systemAccent={snapshot?.appearance.systemAccent} />
        )}
        {settings && page === "topbar" && <TopBar settings={settings} />}
        {settings && page === "dock" && <Dock settings={settings} />}
        {settings && page === "widgets" && <Widgets settings={settings} />}
        {settings && page === "weather" && <Weather settings={settings} />}
        {settings && page === "aircraft" && <Aircraft settings={settings} />}
        {settings && page === "lol" && <Lol settings={settings} />}
        {snapshot && settings && page === "windows" && <Windows settings={settings} />}
        {snapshot && settings && page === "general" && <General settings={settings} hotkey={snapshot.search.hotkey} />}
        {snapshot && page === "about" && <About key={opening} version={snapshot.appVersion} update={snapshot.update} />}
      </main>
    </div>
  );
}
