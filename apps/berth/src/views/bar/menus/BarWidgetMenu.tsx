import type { BarMenuEntry, WidgetManifest } from "@berth/widgets";
import { intents } from "../../../lib/ipc";
import { plainName } from "../../../lib/plainName";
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
 * sends its action to the widget's source), « Recharger » for an installed widget whose view froze, then « Réglages de X… » when it has a page (an installed one always has), « Modifier la barre… », and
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

  const openSettings = () => {
    if (page === undefined) return;
    send("open_settings", intents.openSettings(page, { highlight: true, ...(external && { target: { external: external.id } }) }).finally(onClose));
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
    // A missing payload would leave the command's `payload` argument out, and Rust's
    // `serde_json::Value` refuses a missing argument: `null` reaches it.
    send("bar_widget_action", intents.barWidgetAction(widget, entry.action, entry.payload ?? null));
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
          {own.map((entry, index) => (
            <MenuItem
              // Several entries can share an action (`open`, one per card): the index keeps the keys unique.
              key={`${index}:${entry.action}`}
              label={entry.label}
              icon={entry.glyph === undefined ? undefined : <Glyph d={entry.glyph} />}
              disabled={entry.disabled === true}
              onSelect={() => choose(entry)}
            />
          ))}
          <MenuRule />
        </>
      ) : null}
      {external?.bar?.state.kind === "stopped" ? <MenuItem label="Recharger" onSelect={reload} /> : null}
      {page !== undefined ? <MenuItem label={`Réglages de ${plainName(manifest.name)}…`} onSelect={openSettings} /> : null}
      <MenuItem label="Modifier la barre…" onSelect={editBar} />
      <MenuRule />
      <MenuItem label="Retirer de la barre" danger onSelect={remove} />
    </Popup>
  );
}
