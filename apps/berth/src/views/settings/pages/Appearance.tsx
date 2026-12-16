import { useWornTheme } from "../../../lib/accent";
import { intents } from "../../../lib/ipc";
import type { AccentView, Motion, SettingsView, SystemAccent, ThemeChoice } from "../../../lib/snapshot";
import { ColorPicker } from "../controls/ColorPicker";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Swatches } from "../controls/Swatches";
import { Page } from "../Page";
import { send } from "./send";

const THEMES: readonly { theme: ThemeChoice; label: string }[] = [
  { theme: "auto", label: "Auto" },
  { theme: "light", label: "Clair" },
  { theme: "dark", label: "Sombre" },
];

const MOTIONS: readonly { motion: Motion; label: string }[] = [
  { motion: "system", label: "Comme Windows" },
  { motion: "reduced", label: "Réduites" },
  { motion: "none", label: "Aucune" },
];

/**
 * The Appearance page: the theme of Berth's windows, the accent (five presets, Windows or a free
 * colour picked on the page), then one « Transparence » slider, from opaque (0) to the full
 * translucent glass (100), and the animations.
 * @param props - `settings` of the snapshot, its resolved `accent` (to tell when it was adjusted), and
 * `systemAccent`, Windows' accent in both themes as the snapshot carries it whatever the choice
 * (`null` when Windows gave none), which the Windows swatch shows.
 */
export function Appearance({ settings, accent, systemAccent }: { settings: SettingsView; accent?: AccentView; systemAccent?: SystemAccent | null }) {
  const worn = useWornTheme();
  const adjusted = accent?.[worn].adjusted === true;
  return (
    <Page title="Apparence" subtitle="La matière des surfaces de Berth.">
      <Group>
        <div className="berth-row berth-seg-row">
          <span>
            <span className="berth-row-label">Thème</span>
            <span className="berth-row-desc">Celui de Windows, ou toujours clair ou sombre.</span>
          </span>
          <div className="berth-seg" role="group" aria-label="Thème">
            {THEMES.map(({ theme, label }) => (
              <button key={theme} type="button" aria-pressed={settings.theme === theme} onClick={() => send("set_theme", intents.setTheme(theme))}>
                {label}
              </button>
            ))}
          </div>
        </div>
        <div className="berth-row berth-accent-row">
          <span>
            <span className="berth-row-label">Couleur d'accent</span>
            <span className="berth-row-desc">Celle des boutons, des sélections et des widgets.</span>
            {adjusted && <span className="berth-row-desc">Ajustée pour rester lisible</span>}
          </span>
          <Swatches accent={settings.accent} custom={settings.accentCustom} windows={systemAccent ?? undefined} />
        </div>
        <div className="berth-row">
          <span className="berth-row-label">Couleur libre</span>
          <span className="berth-row-desc">
            Glissez dans la zone et sur la bande de teinte, ou tapez un code. Validée au relâchement ou avec Entrée.
          </span>
          <ColorPicker value={settings.accentCustom} selected={settings.accent === "custom"} />
        </div>
      </Group>
      <Group>
        <Range
          label="Transparence"
          value={settings.glassPct}
          min={0}
          max={100}
          step={5}
          unit="%"
          ends={["Opaque", "Translucide"]}
          onCommit={(pct) => send("set_glass_pct", intents.setGlassPct(pct))}
        />
      </Group>
      <p className="berth-caption">0 : opaque. 100 : translucide. S'applique à toutes les fenêtres de Berth.</p>
      <Group>
        <div className="berth-row berth-seg-row">
          <span>
            <span className="berth-row-label">Animations</span>
            <span className="berth-row-desc">Réduites : plus de mouvement, les fondus restent. Aucune : tout est instantané.</span>
          </span>
          <div className="berth-seg" role="group" aria-label="Animations">
            {MOTIONS.map(({ motion, label }) => (
              <button
                key={motion}
                type="button"
                aria-pressed={settings.motion === motion}
                onClick={() => send("set_motion", intents.setMotion(motion))}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
      </Group>
      <p className="berth-caption">Les icônes de la zone de notification suivent le thème de Windows.</p>
    </Page>
  );
}
