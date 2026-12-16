import { intents } from "../../../lib/ipc";
import type { SettingsView, ThemeChoice } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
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

/**
 * The Appearance page: the theme of Berth's windows, then one card per tile surface, each
 * with a preview of the material. Only {@link AVAILABLE_SURFACES} can be chosen.
 * @param props - `settings` of the snapshot.
 */
export function Appearance({ settings }: { settings: SettingsView }) {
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
