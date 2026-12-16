import { intents } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import { send } from "./send";
import { SnapPreview } from "./SnapPreview";

/** The shortcuts as the page lists them: what they do, and their keys. */
const SHORTCUTS: readonly (readonly [label: string, keys: string])[] = [
  ["Moitié gauche, moitié droite", "Ctrl Alt ← →"],
  ["Remplir", "Ctrl Alt ↑"],
  ["Centrer", "Ctrl Alt ↓"],
  ["Quarts", "Ctrl Alt U I J K"],
  ["Tiers", "Ctrl Alt D F G"],
  ["Deux tiers", "Ctrl Alt R Y"],
];

/**
 * The Windows page: the margin around placed windows, fullscreen behaviour and the
 * placement shortcuts.
 * @param props - `settings` of the snapshot.
 */
export function Windows({ settings }: { settings: SettingsView }) {
  return (
    <Page title="Fenêtres" subtitle="Placement au clavier et à la souris, avec la même respiration que le dock.">
      <Group>
        <Range
          label="Marge autour des fenêtres"
          value={settings.windowGap}
          min={0}
          max={24}
          step={2}
          unit="px"
          onCommit={(gap) => send("set_window_gap", intents.setWindowGap(gap))}
        />
        <SnapPreview gap={settings.windowGap} />
      </Group>
      <Group>
        <Switch
          label="Masquer la barre et le dock en plein écran"
          description="F11 ou une vidéo en plein écran prennent tout l'écran."
          checked={settings.fullscreenHidesBar}
          onChange={(on) => send("set_fullscreen_hides_bar", intents.setFullscreenHidesBar(on))}
        />
      </Group>
      <ul className="berth-group berth-keys">
        {SHORTCUTS.map(([label, keys]) => (
          <li key={label}>
            <span>{label}</span>
            <span className="berth-caption">{keys}</span>
          </li>
        ))}
      </ul>
      <p className="berth-caption">L'Alt de droite (AltGr) n'est jamais pris : la frappe passe à l'application.</p>
      <p className="berth-caption">Glisser une fenêtre vers un bord ou un coin la place aussi.</p>
      <p className="berth-caption">Ctrl maintenu pendant le glisser affiche les zones où poser la fenêtre.</p>
      <p className="berth-caption">Sur un écran vertical, les tiers s'empilent de haut en bas.</p>
    </Page>
  );
}
