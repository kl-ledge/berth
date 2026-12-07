import { intents } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import { send } from "./send";

/**
 * The General page: start with Windows, what happens if Berth stops, and quit.
 * @param props - `settings` of the snapshot.
 */
export function General({ settings }: { settings: SettingsView }) {
  return (
    <Page title="Général" subtitle="Démarrage et retour à Windows.">
      <Group>
        <Switch
          label="Lancer Berth au démarrage de Windows"
          checked={settings.autostart}
          onChange={(on) => send("set_autostart", intents.setAutostart(on))}
        />
      </Group>
      <p className="berth-caption">Si Berth s'arrête, même brutalement, la barre des tâches de Windows revient.</p>
      <div>
        <button type="button" className="berth-button" onClick={() => send("quit", intents.quit())}>
          Quitter Berth
        </button>
      </div>
    </Page>
  );
}
