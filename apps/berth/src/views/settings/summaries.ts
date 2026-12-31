import type { SettingsPage } from "../../lib/ipc";
import { barManifestsIn } from "../../lib/manifests";
import type { Snapshot } from "../../lib/snapshot";
import { transparencySummary } from "./pages/Transparency";

const THEMES = { auto: "Auto", light: "Clair", dark: "Sombre" } as const;

/**
 * The widgets chosen for the bar that have a bar view, Berth's or installed without error.
 * @param snapshot - The state.
 * @returns Their kinds, in bar order.
 */
export function shownBarKinds(snapshot: Snapshot): string[] {
  const offered = barManifestsIn(snapshot).map((manifest) => manifest.kind as string);
  return snapshot.settings.barWidgets.filter((kind) => offered.includes(kind));
}

/**
 * The state line shown at the right of a main part's row.
 * @param page - A settings page.
 * @param snapshot - The current snapshot.
 * @returns The summary, or `""` for the widgets' configuration pages.
 */
export function partSummary(page: SettingsPage, snapshot: Snapshot): string {
  const s = snapshot.settings;
  switch (page) {
    case "appearance":
      return `${THEMES[s.theme]} · ${transparencySummary(s.transparency)}`;
    case "topbar": {
      const n = shownBarKinds(snapshot).length;
      return `${s.barPct} % · ${n === 0 ? "aucun widget" : n === 1 ? "1 widget" : `${n} widgets`}`;
    }
    case "dock":
      return `${s.dockPct} %${s.dockHide === "always" ? " · masqué" : ""}`;
    case "widgets": {
      const n = snapshot.tiles.length;
      if (n === 0) return "aucun sur le bureau";
      return `${n} sur le bureau${s.locked ? (n === 1 ? " · verrouillé" : " · verrouillés") : ""}`;
    }
    case "windows":
      return `marge ${s.windowGap} px`;
    case "general":
      return s.autostart ? "au démarrage" : "manuel";
    case "about":
      return snapshot.appVersion;
    default:
      return "";
  }
}
