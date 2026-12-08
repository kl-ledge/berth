import { intents } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Page } from "../Page";
import { send } from "./send";

/**
 * The Top bar page: the size of the bar and its content.
 * @param props - `settings` of the snapshot.
 */
export function TopBar({ settings }: { settings: SettingsView }) {
  return (
    <Page title="Barre du haut" subtitle="La hauteur de la barre et de son contenu.">
      <Group>
        <Range
          label="Taille"
          value={settings.barPct}
          min={75}
          max={150}
          step={5}
          unit="%"
          onCommit={(pct) => send("set_bar_pct", intents.setBarPct(pct))}
        />
      </Group>
    </Page>
  );
}
