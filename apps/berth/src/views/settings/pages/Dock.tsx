import { intents } from "../../../lib/ipc";
import type { DockScreens, SettingsView } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import { FileManagerGroup } from "./FileManagerGroup";
import { send } from "./send";

const SCREENS: readonly { screens: DockScreens; label: string }[] = [
  { screens: "primary", label: "Écran principal" },
  { screens: "all", label: "Tous les écrans" },
];

/**
 * The Dock page: the screens that show a dock, its size, spacing, magnification and file manager.
 * @param props - `settings` of the snapshot.
 */
export function Dock({ settings }: { settings: SettingsView }) {
  return (
    <Page title="Dock" subtitle="Écrans, taille, espacement, loupe et gestionnaire de fichiers.">
      <Group>
        <div className="berth-row berth-seg-row">
          <span>
            <span className="berth-row-label">Écrans</span>
            <span className="berth-row-desc">En bas de l’écran principal, ou de chaque écran.</span>
          </span>
          <div className="berth-seg" role="group" aria-label="Écrans">
            {SCREENS.map(({ screens, label }) => (
              <button
                key={screens}
                type="button"
                aria-pressed={settings.dockScreens === screens}
                onClick={() => send("set_dock_screens", intents.setDockScreens(screens))}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
      </Group>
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
