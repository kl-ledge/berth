import { barManifests } from "@berth/widgets";
import { intents } from "../../../lib/ipc";
import { Group } from "../controls/Group";
import { moved, rowsOf, toggled } from "./barWidgets";
import { send } from "./send";

/** Sends the new list of the bar's widgets. */
const update = (kinds: string[]) => send("set_bar_widgets", intents.setBarWidgets(kinds));

/**
 * The bar's widgets on the Top bar page: one row per widget that has a bar view, with a
 * switch that puts it in the middle of the bar. The widgets in the bar come first, in
 * their bar order, each with « ← » and « → » to move it one place; the bar shows them
 * centred, side by side, in that order.
 * @param props - `chosen`, the settings' `barWidgets`.
 * @returns The group of rows.
 */
export function BarWidgetsGroup({ chosen }: { chosen: readonly string[] }) {
  const manifests = barManifests();
  const rows = rowsOf(
    chosen,
    manifests.map((manifest) => manifest.kind),
  );
  const shown = chosen.filter((kind) => rows.includes(kind));
  return (
    <Group>
      {rows.map((kind) => {
        const manifest = manifests.find((m) => m.kind === kind);
        if (!manifest) return null;
        const place = shown.indexOf(kind);
        const on = place >= 0;
        return (
          <div key={kind} className="berth-row berth-switch-row">
            <span>
              <span className="berth-row-label">{manifest.name}</span>
              <span className="berth-row-desc">{on ? `Dans la barre, en position ${place + 1} sur ${shown.length}` : "Pas dans la barre"}</span>
            </span>
            <span className="berth-bar-widget-actions">
              {on ? (
                <>
                  <button
                    type="button"
                    className="berth-small"
                    aria-label={`Placer ${manifest.name} plus à gauche`}
                    title="Plus à gauche"
                    disabled={place === 0}
                    onClick={() => update(moved(chosen, kind, -1))}
                  >
                    ←
                  </button>
                  <button
                    type="button"
                    className="berth-small"
                    aria-label={`Placer ${manifest.name} plus à droite`}
                    title="Plus à droite"
                    disabled={place === shown.length - 1}
                    onClick={() => update(moved(chosen, kind, 1))}
                  >
                    →
                  </button>
                </>
              ) : null}
              <button
                type="button"
                role="switch"
                className="berth-switch"
                aria-checked={on}
                aria-label={`${manifest.name} dans la barre`}
                onClick={() => update(toggled(chosen, kind, !on))}
              >
                <span aria-hidden="true" />
              </button>
            </span>
          </div>
        );
      })}
    </Group>
  );
}
