import { useState } from "react";
import type { Brightness, MonitorBrightness } from "../../lib/snapshot";
import { useRootSurface } from "../../lib/surface";
import { useSnapshot } from "../../lib/useSnapshot";
import { Clock } from "./Clock";
import { LeftMenus } from "./LeftMenus";
import { Status } from "./Status";
import { Tray } from "./tray/Tray";
import { useBarGlass } from "./useBarGlass";
import { useOpenMenu } from "./useOpenMenu";
import { BarWidgets, shownBarWidgets } from "./BarWidgets";
import "./bar.css";

/** What a screen's brightness is until Rust has read it. */
const READING: Brightness = { kind: "reading" };

/**
 * The brightness of one screen in the snapshot's list; a screen not listed yet is being read.
 * @param list - One entry per connected monitor.
 * @param monitor - The bar's monitor id, from its address.
 * @returns That screen's brightness.
 */
function brightnessOf(list: MonitorBrightness[], monitor: string | null): Brightness {
  return list.find((entry) => entry.monitor === monitor)?.brightness ?? READING;
}

/** Bar scale before the first snapshot arrives, in percent. */
const DEFAULT_BAR_PCT = 100;

/**
 * The view of one top bar window: the bar strip along the top edge (menus on the left;
 * the widgets chosen for the bar in the middle, centred while both sides leave room; notification icons, status and clock on
 * the right) and, while a menu is open, the
 * transparent area the window gains under it, which closes the menu when clicked. The
 * strip is 32 px at 100 % and scales with `barPct`, like the height Rust reserves for it.
 * The strip and its panels wear the snapshot's surface; the strip is see-through only
 * while Rust reports the acrylic behind it.
 * @returns The bar window's content.
 */
export function BarWindow() {
  const snapshot = useSnapshot();
  const menus = useOpenMenu();
  useRootSurface(snapshot?.settings.surface);
  const glass = useBarGlass();
  // A bar window serves one monitor for its whole life (`index.html?view=bar&monitor=<id>`).
  const [monitor] = useState(() => new URLSearchParams(window.location.search).get("monitor"));
  const pct = snapshot?.settings.barPct ?? DEFAULT_BAR_PCT;
  return (
    <>
      {/* Only while a menu is open: otherwise there is no area to click, and no Tab stop. */}
      {menus.open ? <button type="button" className="berth-bar-backdrop" aria-label="Fermer le panneau" onClick={menus.close} /> : null}
      {/* See-through only over the acrylic, which Rust takes off while a panel is open. */}
      <div
        className="berth-bar"
        data-glass={glass ? "on" : undefined}
        data-widgets={snapshot && shownBarWidgets(snapshot).length > 0 ? "on" : undefined}
        style={{ zoom: pct / 100 }}
      >
        {snapshot ? (
          <>
            <LeftMenus app={snapshot.bar.app} pct={pct} menus={menus} update={snapshot.update} />
            <BarWidgets snapshot={snapshot} />
            <div className="berth-bar-group">
              <Tray tray={snapshot.bar.tray} pct={pct} menus={menus} />
              <span className="berth-bar-rule" aria-hidden="true" />
              <Status status={snapshot.bar.status} brightness={brightnessOf(snapshot.bar.brightness, monitor)} pct={pct} menus={menus} />
              <Clock pct={pct} menus={menus} />
            </div>
          </>
        ) : null}
      </div>
    </>
  );
}
