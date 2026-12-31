import { registry } from "@berth/widgets";
import { intents } from "../../../lib/ipc";
import type { Snapshot } from "../../../lib/snapshot";
import { Group } from "../controls/Group";
import { Range } from "../controls/Range";
import { Switch } from "../controls/Switch";
import { Page } from "../Page";
import { InstalledWidgets } from "./InstalledWidgets";
import { send } from "./send";
import { Section } from "./widget/Section";
import { WidgetRow } from "./widget/WidgetRow";
import "./widget/widgetPage.css";

/** Props of {@link Widgets}. */
export interface WidgetsProps {
  /** The state. */
  snapshot: Snapshot;
  /** Counts the jumps that asked to install a widget. */
  install?: number;
  /** What the installed widgets' card says at first. */
  said?: string | undefined;
  /** Opens the page of a widget, by its name (see `externalPage`). */
  onOpen: (widget: string) => void;
}

/**
 * The Widgets page: tile scale and layout lock, then the list of the widgets, the installed ones
 * first; each row opens the widget's own page.
 * @param props - See {@link WidgetsProps}.
 */
export function Widgets({ snapshot, install = 0, said, onOpen }: WidgetsProps) {
  const { settings } = snapshot;
  return (
    <Page title="Widgets" subtitle="Sur le bureau et dans la barre du haut.">
      <Group>
        <Range
          label="Taille"
          value={settings.widgetPct}
          min={75}
          max={150}
          step={5}
          unit="%"
          onCommit={(pct) => send("set_widget_pct", intents.setWidgetPct(pct))}
        />
        <Switch
          label="Verrouiller la disposition"
          description="Les widgets ne se déplacent plus à la souris."
          checked={settings.locked}
          onChange={(locked) => send("set_locked", intents.setLocked(locked))}
        />
      </Group>
      <InstalledWidgets snapshot={snapshot} install={install} said={said} onOpen={onOpen} />
      <Section title="Livrés avec Berth">
        <Group>
          {registry.map((manifest) => (
            <WidgetRow key={manifest.kind} widget={manifest.kind} name={manifest.name} icon={manifest.glyph} snapshot={snapshot} onOpen={onOpen} />
          ))}
        </Group>
      </Section>
    </Page>
  );
}
