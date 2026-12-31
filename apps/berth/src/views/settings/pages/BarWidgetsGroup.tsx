import { useId } from "react";
import { intents } from "../../../lib/ipc";
import { barManifestsIn } from "../../../lib/manifests";
import type { Snapshot } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { SwitchButton } from "../controls/Switch";
import { rowsOf, toggled } from "./barWidgets";
import { send } from "./send";

/** Sends the new list of the bar's widgets. */
const update = (kinds: string[]) => send("set_bar_widgets", intents.setBarWidgets(kinds));

/**
 * The bar's widgets on the Top bar page: one row per widget that has a bar view, with a
 * switch that puts it in the middle of the bar. The widgets in the bar come first, in
 * their bar order; the order itself is changed in the bar, as the caption says. Another caption
 * tells what the installed ones cost, as measured: each has a process of its own.
 * @param props - `snapshot`, which lists the installed widgets and those in the bar.
 * @returns The group of rows.
 */
export function BarWidgetsGroup({ snapshot }: { snapshot: Snapshot }) {
  const cost = useId();
  const chosen = snapshot.settings.barWidgets;
  const manifests = barManifestsIn(snapshot);
  const rows = rowsOf(
    chosen,
    manifests.map((manifest) => manifest.kind),
  );
  const shown = chosen.filter((kind) => rows.includes(kind));
  const costs = manifests.some(({ kind }) => snapshot.external.some(({ id }) => id === kind));
  return (
    <>
      <Group label="Widgets de la barre" describedBy={costs ? cost : undefined}>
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
              <SwitchButton label={`${manifest.name} dans la barre`} checked={on} onChange={(next) => update(toggled(chosen, kind, next))} />
            </div>
          );
        })}
      </Group>
      <p className="berth-caption">L'ordre se change dans la barre : clic sur un widget, puis Modifier la barre…</p>
      {costs && (
        <p id={cost} className="berth-caption">
          Le premier widget importé dans la barre prend environ 50 Mo de mémoire, chacun des suivants environ 30 Mo.
        </p>
      )}
    </>
  );
}
