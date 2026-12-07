import { useRootSurface } from "../../lib/surface";
import { useSnapshot } from "../../lib/useSnapshot";
import { Clock } from "./Clock";
import { LeftMenus } from "./LeftMenus";
import { Status } from "./Status";
import { Tray } from "./tray/Tray";
import { useBarGlass } from "./useBarGlass";
import { useOpenMenu } from "./useOpenMenu";
import "./bar.css";

/** Bar scale before the first snapshot arrives, in percent. */
const DEFAULT_BAR_PCT = 100;

/**
 * The view of one top bar window: the bar strip along the top edge (menus on the left;
 * notification icons, status and clock on the right) and, while a menu is open, the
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
  const pct = snapshot?.settings.barPct ?? DEFAULT_BAR_PCT;
  return (
    <>
      {/* Only while a menu is open: otherwise there is no area to click, and no Tab stop. */}
      {menus.open ? (
        <button type="button" className="berth-bar-backdrop" aria-label="Fermer le panneau" onClick={menus.close} />
      ) : null}
      {/* See-through only over the acrylic, which Rust takes off while a panel is open. */}
      <div className="berth-bar" data-glass={glass ? "on" : undefined} style={{ zoom: pct / 100 }}>
        {snapshot ? (
          <>
            <LeftMenus app={snapshot.bar.app} pct={pct} menus={menus} />
            <div className="berth-bar-group">
              <Tray tray={snapshot.bar.tray} pct={pct} menus={menus} />
              <span className="berth-bar-rule" aria-hidden="true" />
              <Status status={snapshot.bar.status} />
              <Clock />
            </div>
          </>
        ) : null}
      </div>
    </>
  );
}
