import { intents } from "../../../lib/ipc";
import type { Snapshot } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Page } from "../Page";
import { BarWidgetsGroup } from "./BarWidgetsGroup";
import { send } from "./send";

/**
 * The Top bar page: the size of the bar and its content, and the widgets shown in its
 * middle, in their order.
 * @param props - `snapshot`, whose settings are shown.
 */
export function TopBar({ snapshot }: { snapshot: Snapshot }) {
  const { settings } = snapshot;
  return (
    <Page title="Barre du haut" subtitle="La hauteur de la barre, et les widgets affichés en son centre.">
      <Group>
        <Range
          label="Taille"
          value={settings.barPct}
          min={75}
          max={150}
          step={5}
          unit="%"
          onCommit={(pct) => send("set_bar_pct", intents.setBarPct(pct))}
        />
      </Group>
      <BarWidgetsGroup snapshot={snapshot} />
    </Page>
  );
}
