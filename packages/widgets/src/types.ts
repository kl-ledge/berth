import type { ComponentType } from "react";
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

/** Everything the registry needs to know about a widget. */
export interface WidgetManifest<D = unknown> {
  kind: WidgetKind;
  /** Name shown in the gallery. */
  name: string;
  /** One-line description shown in the gallery. */
  description: string;
  /** Sizes the widget supports. */
  sizes: readonly WidgetSize[];
  /** Picks the data this widget renders from the snapshot. */
  select(snapshot: Snapshot): D;
  /** Validates this widget's raw entry of `snapshot.widgets`; `null` when it does not fit. */
  parse?(raw: unknown): D | null;
  Component: ComponentType<WidgetProps<D>>;
}
