import { manifestFor } from "@berth/widgets";
import { intents } from "../../../lib/ipc";
import { MenuHeader } from "../../menu/MenuHeader";
import { toggled } from "../../settings/pages/barWidgets";
import { send } from "../send";
import { MenuItem, MenuRule, Popup, type MenuFrame } from "./Popup";

/** Width of a bar widget's menu, from the mockup. */
const WIDTH = 260;

/** What a {@link BarWidgetMenu} needs. */
export interface BarWidgetMenuProps extends MenuFrame {
  /** The widget the menu is about, one of the bar's. */
  widget: string;
  /** The settings' `barWidgets`, for « Retirer de la barre ». */
  chosen: readonly string[];
  /** The monitor of the bar the menu hangs from: « Modifier la barre… » opens the editor there. */
  monitor: string;
}

/**
 * The menu of a widget in the top bar: a header with its icon, its name and its bar hint,
 * then « Réglages du widget… » when it has a settings page, « Modifier la barre… », and
 * « Retirer de la barre » in the danger tone. No moves to the left or right: the bar's
 * editor orders the widgets. The settings page opens while the panel still holds the
 * foreground, then the menu closes (as in the Berth menu); « Modifier la barre… » asks for
 * the editor, which Rust draws in place of the menu; removing closes the menu first.
 * @param props - See {@link BarWidgetMenuProps}.
 * @returns The menu, or nothing for a kind this build does not know.
 */
export function BarWidgetMenu({ widget, chosen, monitor, ...props }: BarWidgetMenuProps) {
  const { onClose, focusFirst } = props;
  const manifest = manifestFor(widget);
  if (!manifest) return null;
  const page = manifest.settingsPage;

  const openSettings = () => {
    if (page === undefined) return;
    send("open_settings", intents.openSettings(page, { highlight: true }).finally(onClose));
  };
  const editBar = () => send("open_panel", intents.openPanel(monitor, { kind: "barEdit" }, 0, focusFirst));
  const remove = () => {
    onClose();
    send("set_bar_widgets", intents.setBarWidgets(toggled(chosen, widget, false)));
  };

  return (
    <Popup {...props} label={manifest.name} width={WIDTH}>
      <MenuHeader glyph={manifest.glyph} name={manifest.name} line={manifest.barHint ?? ""} />
      <MenuRule />
      {page !== undefined ? <MenuItem label="Réglages du widget…" onSelect={openSettings} /> : null}
      <MenuItem label="Modifier la barre…" onSelect={editBar} />
      <MenuRule />
      <MenuItem label="Retirer de la barre" danger onSelect={remove} />
    </Popup>
  );
}
