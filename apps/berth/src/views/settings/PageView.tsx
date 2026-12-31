import type { SettingsPage } from "../../lib/ipc";
import type { Snapshot } from "../../lib/snapshot";
import { About } from "./pages/About";
import { Appearance } from "./pages/Appearance";
import { Dock } from "./pages/Dock";
import { General } from "./pages/General";
import { TopBar } from "./pages/TopBar";
import { Windows } from "./pages/Windows";
import { WidgetPage } from "./pages/widget/WidgetPage";
import { Widgets } from "./pages/Widgets";

/**
 * The settings page on show, drawn from the snapshot; nothing until the first snapshot arrives.
 * @param props - The `page` to show, the `widget` whose page is open under Widgets, `lit` when its settings are the target of a jump, `said` (what the list says at first), `install`, which counts the jumps that asked to install a widget, `allow`, those that asked to allow this one, the `snapshot`, and `opening`, which counts the window's
 * openings so that About starts over with its credits folded; `onWidget` opens a widget's page, or the list with `undefined`.
 * @returns The page, or `null` while there is no snapshot.
 */
export function PageView({
  page,
  widget,
  lit = false,
  said,
  install = 0,
  allow = 0,
  snapshot,
  opening = 0,
  onWidget,
}: {
  page: SettingsPage;
  widget?: string | undefined;
  lit?: boolean;
  said?: string | undefined;
  install?: number;
  allow?: number;
  snapshot: Snapshot | undefined;
  opening?: number;
  onWidget: (widget: string | undefined) => void;
}) {
  if (!snapshot) return null;
  const settings = snapshot.settings;
  return (
    <>
      {page === "appearance" && (
        <Appearance settings={settings} accent={snapshot.appearance.accent} systemAccent={snapshot.appearance.systemAccent} />
      )}
      {page === "topbar" && <TopBar snapshot={snapshot} />}
      {page === "dock" && <Dock settings={settings} />}
      {page === "widgets" && widget === undefined && <Widgets snapshot={snapshot} install={install} said={said} onOpen={onWidget} />}
      {page === "widgets" && widget !== undefined && (
        <WidgetPage kind={widget} snapshot={snapshot} lit={lit} allow={allow} onBack={() => onWidget(undefined)} />
      )}
      {page === "windows" && <Windows settings={settings} />}
      {page === "general" && <General settings={settings} hotkey={snapshot.search.hotkey} />}
      {page === "about" && <About key={opening} version={snapshot.appVersion} update={snapshot.update} whatsNew={snapshot.whatsNew} />}
    </>
  );
}
