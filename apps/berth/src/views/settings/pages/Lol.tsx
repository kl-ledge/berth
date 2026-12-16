import { intents } from "../../../lib/ipc";
import type { LolQueue, SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Page } from "../Page";
import { send } from "./send";

const QUEUES: readonly { queue: LolQueue; label: string }[] = [
  { queue: "solo", label: "Solo" },
  { queue: "flex", label: "Flex" },
];

/**
 * The League of Legends page of « Configuration »: the ranked queue the tile
 * follows, as a two-segment control showing the saved choice.
 * @param props - `settings` of the snapshot.
 */
export function Lol({ settings }: { settings: SettingsView }) {
  return (
    <Page
      title="League of Legends"
      subtitle="Le rang et les dernières parties, lus sur le client du jeu."
      crumb="Réglages › Widgets › League of Legends"
    >
      <Group target>
        <div className="berth-row berth-seg-row">
          <span>
            <span className="berth-row-label">File classée</span>
            <span className="berth-row-desc">Le rang, le taux de victoire et les parties suivent cette file.</span>
          </span>
          <div className="berth-seg" role="group" aria-label="File classée">
            {QUEUES.map(({ queue, label }) => (
              <button
                key={queue}
                type="button"
                aria-pressed={settings.lol.queue === queue}
                onClick={() => send("set_lol_queue", intents.setLolQueue(queue))}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
      </Group>
      <p className="berth-caption">Le profil vient du client League of Legends ouvert sur ce PC. Rien n’est envoyé sur Internet.</p>
    </Page>
  );
}
