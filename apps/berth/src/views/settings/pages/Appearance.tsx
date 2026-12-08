import { intents } from "../../../lib/ipc";
import type { SettingsView } from "../../../lib/snapshot";
import { Page } from "../Page";
import { AVAILABLE_SURFACES, SURFACES } from "../surfaces";
import { send } from "./send";

/** Shown on a surface that cannot be chosen yet. */
const ON_TRIAL = "À l'essai sur cette machine";

/**
 * The Appearance page: one card per tile surface, each with a preview of the
 * material. Only {@link AVAILABLE_SURFACES} can be chosen.
 * @param props - `settings` of the snapshot.
 */
export function Appearance({ settings }: { settings: SettingsView }) {
  return (
    <Page title="Apparence" subtitle="La matière des surfaces de Berth.">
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
