import type { MediaCommand } from "./actions";
import type { LolQueue, WidgetKind } from "./snapshot";

/** A settings page a widget may own. */
export type WidgetSettingsPage = "weather" | "aircraft" | "lol" | "mercedes";

/** What an own menu entry asks of the app: only intents that already exist. */
export type MenuIntent =
  | { intent: "mediaCommand"; action: MediaCommand }
  | { intent: "setLolQueue"; queue: LolQueue }
  | { intent: "openSettings"; page: WidgetSettingsPage }
  | { intent: "setBarWidgets"; kinds: WidgetKind[] }
  /** Sets the setting `key` of the external widget `widget`. */
  | { intent: "setExternal"; widget: WidgetKind; key: string; value: unknown };

/** A row that acts once, then closes the menu. */
export interface MenuAction {
  type: "action";
  /** The row's French label. */
  label: string;
  /** A short secondary text on the right of the row. */
  hint?: string | undefined;
  /** Whether the row is shown but cannot be used. */
  disabled?: boolean | undefined;
  /** What the app does on the click. */
  run: MenuIntent;
}

/** A row with a switch; the menu stays open. */
export interface MenuToggle {
  type: "toggle";
  /** The row's French label. */
  label: string;
  /** Whether the switch is on. */
  on: boolean;
  /** What the app does on the click. */
  run: MenuIntent;
}

/** A row with a segment of choices; the menu stays open. */
export interface MenuChoice {
  type: "choice";
  /** The row's French label. */
  label: string;
  /** The value of the option currently chosen. */
  value: string;
  /** The segments, in order. */
  options: readonly { value: string; label: string; run: MenuIntent }[];
}

/** One entry of a widget's own section. */
export type MenuEntry = MenuAction | MenuToggle | MenuChoice;
