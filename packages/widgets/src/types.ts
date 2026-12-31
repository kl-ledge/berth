import type { ComponentType } from "react";
import type { MenuEntry, WidgetSettingsPage } from "./menu";
import type { Snapshot, WidgetKind, WidgetSize } from "./snapshot";

/** What a widget component receives. */
export interface WidgetProps<D> {
  /** Size of the tile it fills. */
  size: WidgetSize;
  /** The slice of the snapshot the widget declared with `select`. */
  data: D;
  /** The current time, refreshed at every exact minute. */
  now: Date;
}

/** What a widget's view in the top bar receives. */
export interface BarWidgetProps<D> {
  /** The slice of the snapshot the widget declared with `select`. */
  data: D;
  /** The current time, refreshed at every exact minute. */
  now: Date;
}

/** One entry of a widget's own section in its top-bar menu. */
export interface BarMenuEntry {
  /** The row's French label. */
  label: string;
  /** The action's name, sent to the widget's source (its `bar_action`). */
  action: string;
  /** Plain JSON data for the action. */
  payload?: unknown;
  /** Whether the row is shown but cannot be used. */
  disabled?: boolean;
  /** An icon at the row's end, in the second ink: one SVG path in a 24 × 24 box, drawn stroked (2). */
  glyph?: string;
}

/** Everything the registry needs to know about a widget. */
export interface WidgetManifest<D = unknown> {
  kind: WidgetKind;
  /** Name shown in the gallery. */
  name: string;
  /** One-line description shown in the gallery. */
  description: string;
  /** The widget's icon: one SVG path in a 24 × 24 box, drawn stroked (1.8). */
  glyph: string;
  /** The menu header's line: where the widget's data comes from. */
  source(snapshot: Snapshot): string;
  /** The widget's page of Réglages; absent: no « Réglages de <nom>… » entry. */
  settingsPage?: WidgetSettingsPage;
  /** The widget's own menu section, shown before the app's « Afficher dans la barre ». */
  menu?(snapshot: Snapshot): readonly MenuEntry[];
  /** Sizes the widget supports. */
  sizes: readonly WidgetSize[];
  /** Picks the data this widget renders from the snapshot. */
  select(snapshot: Snapshot): D;
  /** Validates this widget's raw entry of `snapshot.widgets`; `null` when it does not fit. */
  parse?(raw: unknown): D | null;
  /**
   * Made-up data for the gallery's preview, the same for the same `now`: it fills every size,
   * names no real person and holds no address. Every widget of Berth has one (`samples.test.tsx`);
   * an installed widget has none.
   */
  sample?(now: Date): D;
  Component: ComponentType<WidgetProps<D>>;
  /**
   * A one-line view for the middle of the top bar, 24 px high; absent when the widget
   * has no bar mode. It reads the same `select` as the tile, and is shown whether or not
   * a tile of the widget is placed.
   */
  Bar?: ComponentType<BarWidgetProps<D>>;
  /** One short line for the bar's widget menu and the bar editor; required with `Bar`. */
  barHint?: string;
  /**
   * Whether the bar view has nothing to show for `data`; the bar then leaves the widget
   * out, separator included, until it has. Absent: always shown.
   */
  barHidden?(data: D): boolean;
  /**
   * Entries shown first in the widget's top-bar menu, before « Réglages du widget… »;
   * each entry's `action` reaches the source's `bar_action`. Absent: none.
   */
  barMenu?: (data: D) => BarMenuEntry[];
}
