import { intents } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import { AddWidget } from "./AddWidget";
import { CitySearch } from "./CitySearch";
import { send } from "./send";

/**
 * The Widgets page: tile scale, layout lock, weather city and the gallery.
 * @param props - `settings` of the snapshot.
 */
export function Widgets({ settings }: { settings: SettingsView }) {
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
        <CitySearch place={settings.place} />
      </Group>
      <AddWidget />
    </Page>
  );
}
