import { intents } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import { FileManagerGroup } from "./FileManagerGroup";
import { send } from "./send";

/**
 * The Dock page: size, spacing, magnification and file manager of the dock.
 * @param props - `settings` of the snapshot.
 */
export function Dock({ settings }: { settings: SettingsView }) {
  return (
    <Page title="Dock" subtitle="Taille, espacement, loupe et gestionnaire de fichiers.">
      <Group>
        <Range
          label="Taille"
          value={settings.dockPct}
          min={75}
          max={150}
          step={5}
          unit="%"
          onCommit={(pct) => send("set_dock_pct", intents.setDockPct(pct))}
        />
        <Range
          label="Espacement"
          value={settings.dockGap}
          min={4}
          max={24}
          step={1}
          unit="px"
          onCommit={(gap) => send("set_dock_gap", intents.setDockGap(gap))}
        />
      </Group>
      <Group>
        <Switch
          label="Loupe au survol"
          description="Les icônes grossissent sous le pointeur."
          checked={settings.dockMagnify}
          onChange={(on) => send("set_dock_magnify", intents.setDockMagnify(on))}
        />
      </Group>
      <FileManagerGroup settings={settings} />
    </Page>
  );
}
