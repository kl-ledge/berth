import { intents } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import { send } from "./send";

/**
 * The Windows page: how Berth behaves around other windows.
 * @param props - `settings` of the snapshot.
 */
export function Windows({ settings }: { settings: SettingsView }) {
  return (
    <Page title="Fenêtres" subtitle="">
      <Group>
        <Switch
          label="Masquer la barre et le dock en plein écran"
          description="F11 ou une vidéo en plein écran prennent tout l'écran."
          checked={settings.fullscreenHidesBar}
          onChange={(on) => send("set_fullscreen_hides_bar", intents.setFullscreenHidesBar(on))}
        />
      </Group>
    </Page>
  );
}
