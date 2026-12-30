import { SIZE_LABELS } from "@berth/widgets";

import { intents } from "../../../lib/ipc";
import { manifestIn } from "../../../lib/manifests";
import type { ExternalWidget, SettingsView, TileView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import type { WidgetSection } from "../jump";
import { Aircraft } from "./Aircraft";
import { ExternalSettings } from "./ExternalSettings";
import { InstalledWidgets } from "./InstalledWidgets";
import { Lol } from "./Lol";
import { Mercedes } from "./Mercedes";
import { send } from "./send";
import { Weather } from "./Weather";

/**
 * The Widgets page: tile scale, layout lock, the tiles on the desktop, the button that opens
 * the widget gallery, the installed widgets, then one section per widget that has options (the installed ones
 * first, then weather, aircraft, League of Legends, Mercedes).
 * @param props - `settings`, `tiles`, `widgets` (the widgets' data) and `external` (the installed widgets) of the snapshot, `section` when a jump asked for one widget's section (its card is the one lit) and `install`, which counts the jumps that asked to install a widget.
 */
export function Widgets({
  settings,
  tiles,
  section,
  widgets = {},
  external = [],
  install = 0,
}: {
  settings: SettingsView;
  tiles: readonly TileView[];
  section?: WidgetSection | undefined;
  widgets?: Record<string, unknown>;
  external?: ExternalWidget[];
  install?: number;
}) {
  return (
    <Page title="Widgets" subtitle="Les tuiles posées sur le bureau.">
      <Group>
        <Range
          label="Taille"
          value={settings.widgetPct}
          min={75}
          max={150}
          step={5}
          unit="%"
          onCommit={(pct) => send("set_widget_pct", intents.setWidgetPct(pct))}
        />
      </Group>
      <Group>
        <Switch
          label="Verrouiller la disposition"
          description="Les widgets ne se déplacent plus à la souris."
          checked={settings.locked}
          onChange={(locked) => send("set_locked", intents.setLocked(locked))}
        />
      </Group>
      <Group>
        <div className="berth-row">
          <span className="berth-row-label">Sur le bureau</span>
          {tiles.length === 0 ? (
            <p className="berth-caption">Aucun widget sur le bureau.</p>
          ) : (
            <ul className="berth-placed">
              {tiles.map((tile) => (
                <li key={tile.id}>
                  <span>{manifestIn({ external }, tile.kind)?.name ?? tile.kind}</span>
                  <span className="berth-placed-size">{SIZE_LABELS[tile.size]}</span>
                </li>
              ))}
            </ul>
          )}
          <button type="button" className="berth-accent-button" onClick={() => send("open_widget_gallery", intents.openWidgetGallery())}>
            Ajouter un widget…
          </button>
        </div>
      </Group>
      <InstalledWidgets widgets={external} tiles={tiles} install={install} />
      <ExternalSettings widgets={external} section={section} />
      <Weather settings={settings} target={section === "weather"} />
      <Aircraft settings={settings} target={section === "aircraft"} />
      <Lol settings={settings} target={section === "lol"} />
      <Mercedes settings={settings} widget={widgets["mercedes"]} target={section === "mercedes"} />
    </Page>
  );
}
