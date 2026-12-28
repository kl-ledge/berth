import type { CSSProperties } from "react";
import type { SettingsPage } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";
import { shownBarKinds } from "../summaries";
import { PREVIEW, previewGeometry, zoneOf, type Rect, type Zone } from "./geometry";
import "./preview.css";

const ZONES: Zone[] = ["appearance", "windows", "widgets", "topbar", "dock"];
const DOCK_ICONS = ["var(--at-coral)", "#e0a64a", "#5b8def", "#3a3632", "#f2c94c", "#8a847c"];

function box(r: Rect): CSSProperties {
  return { left: r.x, top: r.y, width: r.w, height: r.h };
}

/**
 * The drawing of the screen at the top of the settings: bar, tiles, a window and the dock,
 * sized by the current settings; each zone selects its page.
 * @param props - `settings` to draw, `page` on show (its zone is framed), `onSelect` called with a clicked zone's page.
 * @returns The preview.
 */
export function ScreenPreview(props: { settings: SettingsView; page: SettingsPage; onSelect: (page: SettingsPage) => void }) {
  const { settings, page, onSelect } = props;
  const g = previewGeometry(settings, shownBarKinds(settings.barWidgets));
  const current = zoneOf(page);
  return (
    <div
      className="berth-pv"
      aria-hidden="true"
      data-glass={settings.glassPct > 0 ? "on" : undefined}
      style={{ width: PREVIEW.width, height: PREVIEW.height }}
    >
      <div className="berth-pv-bar" data-bare={settings.bare.topbar ? "" : undefined} style={box(g.zones.topbar)}>
        <i className="berth-pv-mark" />
        <i className="berth-pv-line" style={{ width: 26 }} />
        {g.chips.map((chip) => (
          <i key={chip.kind} className="berth-pv-chip" data-accent={chip.accent ? "" : undefined} style={{ width: chip.w }} />
        ))}
        <i className="berth-pv-line" style={{ width: 30, marginLeft: "auto" }} />
      </div>
      {g.tiles.map((t, i) => (
        <div key={i} className="berth-pv-tile" data-bare={settings.bare.widgets ? "" : undefined} style={box(t)} />
      ))}
      <div className="berth-pv-win" style={box(g.win)}>
        <i className="berth-pv-title" />
      </div>
      <div
        className="berth-pv-dock"
        data-bare={settings.bare.dock ? "" : undefined}
        data-hidden={g.dock.hidden ? "true" : undefined}
        style={{ bottom: g.dock.bottom, height: g.dock.h, gap: g.dock.gap }}
      >
        {DOCK_ICONS.map((color, i) => (
          <i key={i} style={{ width: g.dock.icon, height: g.dock.icon, background: color }} />
        ))}
      </div>
      {ZONES.map((zone) => (
        <button
          key={zone}
          type="button"
          tabIndex={-1}
          className="berth-pv-zone"
          data-part={zone}
          data-current={current === zone ? "" : undefined}
          style={box(g.zones[zone])}
          onClick={() => onSelect(zone)}
        />
      ))}
    </div>
  );
}
