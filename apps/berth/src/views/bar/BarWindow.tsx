import { useState } from "react";
import { useRootFade } from "../../lib/surface";
import { useRootMotion } from "../../lib/motion";
import { useRootTheme } from "../../lib/theme";
import { useRootAccent } from "../../lib/accent";
import { useSnapshot } from "../../lib/useSnapshot";
import { Clock } from "./Clock";
import { LeftMenus } from "./LeftMenus";
import { Status } from "./Status";
import { Tray } from "./tray/Tray";
import { useBarGlass } from "./useBarGlass";
import { useBarPanel } from "./useBarPanel";
import { BarWidgets, shownBarWidgets } from "./BarWidgets";
import "./bar.css";

/**
 * The view of one top bar window, the strip along the top edge: menus on the left; the
 * widgets chosen for the bar in the middle, centred while both sides leave room;
 * notification icons, status and clock on the right. The window is the strip alone: the
 * panels its buttons open are drawn by the panel window (`views/panel`), and the bar
 * reads which one is open from the snapshot, to press its button. The strip is 32 px at
 * 100 % and scales with `barPct`, like the height Rust reserves for it. It fades
 * by its own transparency, down to no ground at 100, in the Theme setting's theme; nothing is
 * painted before the first snapshot, which says how much of its ground is left.
 * @returns The bar window's content.
 */
export function BarWindow() {
  const snapshot = useSnapshot();
  useRootFade(snapshot?.settings.worn.topbar);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootMotion(snapshot?.settings.motion);
  const glass = useBarGlass();
  // A bar window serves one monitor for its whole life (`index.html?view=bar&monitor=<id>`).
  const [monitor] = useState(() => new URLSearchParams(window.location.search).get("monitor"));
  const panel = useBarPanel(monitor, snapshot?.bar.panel);
  if (!snapshot) return null;
  const pct = snapshot.settings.barPct;
  // The editor's zone shows even with no widget, so the strip keeps its centre for it.
  const editing = panel.open?.kind === "barEdit";
  return (
    <div
      className="berth-bar"
      data-glass={glass ? "on" : undefined}
      data-widgets={editing || shownBarWidgets(snapshot).length > 0 ? "on" : undefined}
      style={{ zoom: pct / 100 }}
    >
      <LeftMenus app={snapshot.bar.app} pct={pct} panel={panel} />
      <BarWidgets snapshot={snapshot} editing={editing} zoom={pct / 100} panel={panel} />
      <div className="berth-bar-group">
        <Tray tray={snapshot.bar.tray} pct={pct} panel={panel} />
        <span className="berth-bar-rule" aria-hidden="true" />
        <Status status={snapshot.bar.status} pct={pct} panel={panel} />
        <Clock panel={panel} />
      </div>
    </div>
  );
}
