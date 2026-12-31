import type { BarMenuEntry, WidgetManifest } from "@berth/widgets";
import { intents, type SettingsTarget } from "../../../lib/ipc";
import type { ExternalWidget } from "../../../lib/snapshot";
import { MenuHeader } from "../../menu/MenuHeader";
import { toggled } from "../../settings/pages/barWidgets";
import { send } from "../send";
import { MenuItem, MenuRule, Popup, type MenuFrame } from "./Popup";

/** Width of a bar widget's menu, from the mockup. */
const WIDTH = 260;

/** A widget entry's icon: its path in a 24 × 24 box, stroked in the current colour, at 14 px. */
function Glyph({ d }: { d: string }) {
  return (
    <svg width={14} height={14} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="round" strokeLinejoin="round">
      <path d={d} />
    </svg>
  );
}

/**
 * Each entry with a key of its label and action: a new line keeps the focus on the same one. The
 * payload tells apart those alike: once one goes, the focus leaves it instead of passing to another.
 */
function keyed(entries: readonly BarMenuEntry[]): [string, BarMenuEntry][] {
  const alike = (entry: BarMenuEntry) => entries.filter(({ label, action }) => label === entry.label && action === entry.action).length > 1;
  const seen = new Map<string, number>();
  return entries.map((entry) => {
    const name = JSON.stringify(alike(entry) ? [entry.label, entry.action, entry.payload] : [entry.label, entry.action]);
    const count = seen.get(name) ?? 0;
    seen.set(name, count + 1);
    return [`${count}:${name}`, entry];
  });
}

/** What a {@link BarWidgetMenu} needs. */
export interface BarWidgetMenuProps extends MenuFrame {
  /** The widget the menu is about, one of the bar's. */
  manifest: WidgetManifest;
  /** The same, when it is an installed one. */
  external: ExternalWidget | undefined;
  /** The settings' `barWidgets`, for « Retirer de la barre ». */
  chosen: readonly string[];
  /** What the widget's `select` gave from the snapshot, for its `barMenu`. */
  data: unknown;
  /** The monitor of the bar the menu hangs from: « Modifier la barre… » opens the editor there. */
  monitor: string;
}

/**
 * The menu of a widget in the top bar: a header with its icon, its name and its bar hint,
 * then the entries of the widget's own `barMenu` (with their icon at the end) and a rule (choosing one closes the menu and
 * sends its action to the widget's source, or to the installed widget's program). An installed widget may then have
 * « Autoriser… » while it waits for an agreement, « Relancer » once its program gave up, and « Recharger » once its view froze. Then « Réglages de X… » when it has a page (an installed one always has), « Modifier la barre… », and
 * « Retirer de la barre » in the danger tone. No moves to the left or right: the bar's
 * editor orders the widgets. The settings page opens while the panel still holds the
 * foreground, then the menu closes (as in the Berth menu); « Modifier la barre… » asks for
 * the editor, which Rust draws in place of the menu; removing closes the menu first.
 * @param props - See {@link BarWidgetMenuProps}.
 * @returns The menu.
 */
export function BarWidgetMenu({ manifest, external, chosen, data, monitor, ...props }: BarWidgetMenuProps) {
  const { onClose, focusFirst } = props;
  const widget = manifest.kind;
  const page = external ? "widgets" : manifest.settingsPage;

  const openSettings = (target: SettingsTarget | undefined) => {
    if (page === undefined) return;
    send("open_settings", intents.openSettings(page, { highlight: true, ...(target && { target }) }).finally(onClose));
  };
  const editBar = () => send("open_panel", intents.openPanel(monitor, { kind: "barEdit" }, 0, focusFirst));
  let own: BarMenuEntry[] = [];
  try {
    own = manifest.barMenu?.(data) ?? [];
  } catch (error) {
    console.error("bar menu failed", error);
  }
  const choose = (entry: BarMenuEntry) => {
    onClose();
    const { action, payload = null } = entry;
    // A missing payload would leave the command's `payload` argument out, and Rust's
    // `serde_json::Value` refuses a missing argument: `null` reaches it.
    if (external) send("external_bar_action", intents.externalBarAction(external.id, action, payload));
    else send("bar_widget_action", intents.barWidgetAction(widget, action, payload));
  };
  const restart = () => {
    onClose();
    send("external_restart", intents.externalRestart(widget));
  };
  const reload = () => {
    onClose();
    send("external_bar_reload", intents.externalBarReload(widget));
  };
  const remove = () => {
    onClose();
    send("set_bar_widgets", intents.setBarWidgets(toggled(chosen, widget, false)));
  };

  return (
    <Popup {...props} label={manifest.name} width={WIDTH}>
      <MenuHeader glyph={manifest.glyph} name={manifest.name} line={manifest.barHint ?? ""} />
      <MenuRule />
      {own.length > 0 ? (
        <>
          {keyed(own).map(([key, entry]) => (
            <MenuItem
              key={key}
              label={entry.label}
              icon={entry.glyph === undefined ? undefined : <Glyph d={entry.glyph} />}
              disabled={entry.disabled === true}
              onSelect={() => choose(entry)}
            />
          ))}
          <MenuRule />
        </>
      ) : null}
      {external?.allowed === false ? <MenuItem label="Autoriser…" onSelect={() => openSettings({ allow: external.id })} /> : null}
      {external?.allowed && external.program?.state === "stopped" ? <MenuItem label="Relancer" onSelect={restart} /> : null}
      {external?.bar?.state.kind === "stopped" ? <MenuItem label="Recharger" onSelect={reload} /> : null}
      {page !== undefined ? (
        <MenuItem label={`Réglages de ${manifest.name}…`} onSelect={() => openSettings(external && { external: external.id })} />
      ) : null}
      <MenuItem label="Modifier la barre…" onSelect={editBar} />
      <MenuRule />
      <MenuItem label="Retirer de la barre" danger onSelect={remove} />
    </Popup>
  );
}
