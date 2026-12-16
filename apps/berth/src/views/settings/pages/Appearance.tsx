import { useWornTheme } from "../../../lib/accent";
import { intents } from "../../../lib/ipc";
import type { AccentView, Motion, SettingsView, ThemeChoice } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Swatches } from "../controls/Swatches";
import { Page } from "../Page";
import { AVAILABLE_SURFACES, SURFACES } from "../surfaces";
import { send } from "./send";

/** Shown on a surface that cannot be chosen yet. */
const ON_TRIAL = "À l'essai sur cette machine";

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
 * The Appearance page: the theme of Berth's windows, then one card per tile surface, each
 * with a preview of the material. Only {@link AVAILABLE_SURFACES} can be chosen.
 * @param props - `settings` of the snapshot, its resolved `accent` (to tell when it was adjusted), and
 * `systemAccent`, Windows' accent as the snapshot carries it whatever the choice (`null` when Windows
 * gave none), which the Windows swatch shows.
 */
export function Appearance({ settings, accent, systemAccent }: { settings: SettingsView; accent?: AccentView; systemAccent?: string | null }) {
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
      </Group>
      <Group>
        <Range
          label="Transparence"
          value={settings.glassPct}
          min={0}
          max={100}
          step={5}
          unit="%"
          disabled={settings.surface === "opaque"}
          ends={["Opaque", "Comme aujourd'hui"]}
          onCommit={(pct) => send("set_glass_pct", intents.setGlassPct(pct))}
        />
      </Group>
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
      <div className="berth-surfaces">
        {SURFACES.map(({ surface, label }) => {
          const available = AVAILABLE_SURFACES.includes(surface);
          const current = settings.surface === surface;
          return (
            <button
              key={surface}
              type="button"
              className="berth-surface"
              data-surface={surface}
              aria-pressed={current}
              disabled={!available}
              onClick={() => {
                if (available && !current) send("set_surface", intents.setSurface(surface));
              }}
            >
              <span className="berth-surface-preview" aria-hidden="true">
                <span />
                <span />
                <span />
              </span>
              <span className="berth-surface-name">
                <span>{label}</span>
                <span className="berth-surface-dot" aria-hidden="true" />
              </span>
              {!available && <span className="berth-surface-note">{ON_TRIAL}</span>}
            </button>
          );
        })}
      </div>
      <p className="berth-caption">S'applique aux widgets et à la barre du haut.</p>
    </Page>
  );
}
