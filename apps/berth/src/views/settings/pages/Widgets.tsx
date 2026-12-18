import { SIZE_LABELS, registry } from "@berth/widgets";

import { intents } from "../../../lib/ipc";
import type { SettingsView, TileView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import type { WidgetSection } from "../jump";
import { Aircraft } from "./Aircraft";
import { Lol } from "./Lol";
import { Mercedes } from "./Mercedes";
import { send } from "./send";
import { Weather } from "./Weather";

/**
 * The Widgets page: tile scale, layout lock, the tiles on the desktop, the button that opens
 * the widget gallery, then one section per widget that has options (weather, aircraft, League of Legends, Mercedes).
 * @param props - `settings`, `tiles` and `widgets` (the widgets' data) of the snapshot, and `section` when a jump asked for one widget's section (its card is the one lit).
 */
export function Widgets({
  settings,
  tiles,
  section,
  widgets = {},
}: {
  settings: SettingsView;
  tiles: readonly TileView[];
  section?: WidgetSection | undefined;
  widgets?: Record<string, unknown>;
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
                  <span>{registry.find((m) => m.kind === tile.kind)?.name ?? tile.kind}</span>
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
      <Weather settings={settings} target={section === "weather"} />
      <Aircraft settings={settings} target={section === "aircraft"} />
      <Lol settings={settings} target={section === "lol"} />
      <Mercedes settings={settings} widget={widgets["mercedes"]} target={section === "mercedes"} />
    </Page>
  );
}
