import type { MenuEntry, MenuIntent, WidgetManifest } from "@berth/widgets";
import { intents } from "../../lib/ipc";
import type { Snapshot } from "../../lib/snapshot";

/** The command each menu intent sends, for the log of a refusal. */
export const MENU_COMMANDS: Readonly<Record<MenuIntent["intent"], string>> = {
  mediaCommand: "media_command",
  setLolQueue: "set_lol_queue",
  openSettings: "open_settings",
  setBarWidgets: "set_bar_widgets",
  setExternal: "external_set",
};

/**
 * A widget's own menu section: the entries its manifest declares, then « Afficher dans la
 * barre » when the widget has a bar view (turning it on adds the widget last in the bar).
 * @param manifest - The widget's manifest.
 * @param snapshot - The state the entries read.
 * @returns The section's entries, top to bottom; empty when the widget has none.
 */
export function ownEntries(manifest: WidgetManifest, snapshot: Snapshot): MenuEntry[] {
  const entries: MenuEntry[] = [...(manifest.menu?.(snapshot) ?? [])];
  if (manifest.Bar) {
    const { barWidgets } = snapshot.settings;
    const on = barWidgets.includes(manifest.kind);
    const kinds = on ? barWidgets.filter((kind) => kind !== manifest.kind) : [...barWidgets, manifest.kind];
    entries.push({ type: "toggle", label: "Afficher dans la barre", on, run: { intent: "setBarWidgets", kinds } });
  }
  return entries;
}

/**
 * Sends what a menu entry asks of the app, with the command's own arguments. A widget page
 * opened from a menu lights its target card (`highlight`).
 * @param run - The entry's intent.
 * @returns The command's pending result.
 */
export function runMenuIntent(run: MenuIntent): Promise<unknown> {
  switch (run.intent) {
    case "mediaCommand":
      return intents.mediaCommand(run.action);
    case "setLolQueue":
      return intents.setLolQueue(run.queue);
    case "openSettings":
      return intents.openSettings(run.page, { highlight: true });
    case "setBarWidgets":
      return intents.setBarWidgets(run.kinds);
    case "setExternal":
      return intents.setExternal(run.widget, run.key, run.value);
  }
}
