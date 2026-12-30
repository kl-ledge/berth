import type { SettingsPage } from "../../lib/ipc";
import type { Snapshot } from "../../lib/snapshot";
import type { WidgetSection } from "./jump";
import { About } from "./pages/About";
import { Appearance } from "./pages/Appearance";
import { Dock } from "./pages/Dock";
import { General } from "./pages/General";
import { TopBar } from "./pages/TopBar";
import { Windows } from "./pages/Windows";
import { Widgets } from "./pages/Widgets";

/**
 * The settings page on show, drawn from the snapshot; nothing until the first snapshot arrives.
 * @param props - The `page` to show, the `section` of the Widgets page a jump asked for, `install`, which counts the jumps that asked to install a widget, the `snapshot`, and `opening`, which counts the window's
 * openings so that About starts over with its credits folded.
 * @returns The page, or `null` while there is no snapshot.
 */
export function PageView({
  page,
  section,
  install = 0,
  snapshot,
  opening = 0,
}: {
  page: SettingsPage;
  section?: WidgetSection | undefined;
  install?: number;
  snapshot: Snapshot | undefined;
  opening?: number;
}) {
  if (!snapshot) return null;
  const settings = snapshot.settings;
  return (
    <>
      {page === "appearance" && (
        <Appearance settings={settings} accent={snapshot.appearance.accent} systemAccent={snapshot.appearance.systemAccent} />
      )}
      {page === "topbar" && <TopBar settings={settings} />}
      {page === "dock" && <Dock settings={settings} />}
      {page === "widgets" && (
        <Widgets
          settings={settings}
          tiles={snapshot.tiles}
          widgets={snapshot.widgets}
          external={snapshot.external}
          section={section}
          install={install}
        />
      )}
      {page === "windows" && <Windows settings={settings} />}
      {page === "general" && <General settings={settings} hotkey={snapshot.search.hotkey} />}
      {page === "about" && <About key={opening} version={snapshot.appVersion} update={snapshot.update} whatsNew={snapshot.whatsNew} />}
    </>
  );
}
