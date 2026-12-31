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

/** What the bar, the widgets, the dock and Berth's windows each wear, in percent. */
function wornBy({ bare, glassPct }: SettingsView) {
  return {
    topbar: bare.topbar ? 100 : glassPct,
    widgets: bare.widgets ? 100 : glassPct,
    dock: bare.dock ? 100 : glassPct,
    windows: glassPct,
  };
}

/** A part's transparency as `preview.css` reads it. */
const fade = (pct: number) => ({ "--t": String(pct / 100) }) as CSSProperties;
/** Marks a part with no background. */
const bare = (pct: number) => (pct === 100 ? "" : undefined);

/**
 * The drawing of the screen at the top of the settings: bar, tiles, a window and the dock,
 * sized and faded by the current settings; each zone selects its page.
 * @param props - `settings` to draw, `page` on show (its zone is framed), `onSelect` called with a clicked zone's page.
 * @returns The preview.
 */
export function ScreenPreview(props: { settings: SettingsView; page: SettingsPage; onSelect: (page: SettingsPage) => void }) {
  const { settings, page, onSelect } = props;
  const g = previewGeometry(settings, shownBarKinds(settings.barWidgets));
  const worn = wornBy(settings);
  const current = zoneOf(page);
  return (
    <div className="berth-pv" aria-hidden="true" style={{ width: PREVIEW.width, height: PREVIEW.height }}>
      <div className="berth-pv-bar" data-bare={bare(worn.topbar)} style={{ ...box(g.zones.topbar), ...fade(worn.topbar) }}>
        <i className="berth-pv-mark" />
        <i className="berth-pv-line" style={{ width: 26 }} />
        {g.chips.map((chip) => (
          <i key={chip.kind} className="berth-pv-chip" data-accent={chip.accent ? "" : undefined} style={{ width: chip.w }} />
        ))}
        <i className="berth-pv-line" style={{ width: 30, marginLeft: "auto" }} />
      </div>
      {g.tiles.map((t, i) => (
        <div key={i} className="berth-pv-tile" data-bare={bare(worn.widgets)} style={{ ...box(t), ...fade(worn.widgets) }} />
      ))}
      <div className="berth-pv-win" style={{ ...box(g.win), ...fade(worn.windows) }}>
        <i className="berth-pv-title" />
      </div>
      <div
        className="berth-pv-dock"
        data-bare={bare(worn.dock)}
        data-hidden={g.dock.hidden ? "true" : undefined}
        style={{ bottom: g.dock.bottom, height: g.dock.h, gap: g.dock.gap, ...fade(worn.dock) }}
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
