import { useId } from "react";
import { intents } from "../../../lib/ipc";
import type { HotkeyState, SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import { send } from "./send";

/**
 * The General page: start with Windows, what happens if Berth stops, and quit.
 * @param props - `settings` of the snapshot, and the `hotkey` state of its search.
 */
export function General({ settings, hotkey }: { settings: SettingsView; hotkey: HotkeyState }) {
  const takenId = useId();
  const taken = hotkey === "taken";
  return (
    <Page title="Général" subtitle="Démarrage et retour à Windows.">
      <Group>
        <Switch
          label="Lancer Berth au démarrage de Windows"
          checked={settings.autostart}
          onChange={(on) => send("set_autostart", intents.setAutostart(on))}
        />
        <Switch
          label="Ouvrir la recherche avec Alt+Espace"
          describedBy={taken ? takenId : undefined}
          checked={settings.searchHotkey}
          onChange={(on) => send("set_search_hotkey", intents.setSearchHotkey(on))}
        />
      </Group>
      {taken && (
        <p id={takenId} className="berth-caption">
          Alt+Espace est déjà utilisé par une autre application.
        </p>
      )}
      <p className="berth-caption">Si Berth s'arrête, même brutalement, la barre des tâches de Windows revient.</p>
      <div>
        <button type="button" className="berth-button" onClick={() => send("quit", intents.quit())}>
          Quitter Berth
        </button>
      </div>
    </Page>
  );
}
