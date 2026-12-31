import { plainName } from "./plainName";
import { cellsOf, manifestFor, registry, widgetSizeOf, type BarMenuEntry, type MenuEntry, type TileSize, type WidgetManifest } from "@berth/widgets";
import { ExternalLine, type ExternalLineData } from "../views/bar/ExternalLine";
import type { ExternalSetting, ExternalWidget, Snapshot, WidgetKind } from "./snapshot";

/** The icon of a widget that brings none: a box (docs/mockups/berth-external-widgets.html). */
export const BOX = "M4 8l8-4 8 4v8l-8 4-8-4zM4 8l8 4 8-4M12 12v8";

/**
 * Whether `id` can be a widget's kind, as Rust checks it: a folder in error may have any name.
 * @param id - A folder's name.
 * @returns Whether it is one.
 */
export function isWidgetId(id: string): boolean {
  return /^[a-z][a-z0-9-]{1,31}$/.test(id);
}

/** An external view is not a component: its tile hosts it in a frame (`ExternalFrame`). */
const Nothing = () => null;

/** The menu row of `setting`, if the widget asks for one and shows it now: a toggle or a choice, never another type. */
function menuEntry(widget: ExternalWidget, setting: ExternalSetting): MenuEntry[] {
  if (!setting.menu || widget.hidden.includes(setting.id)) return [];
  const value = widget.values[setting.id];
  const run = (next: unknown) => ({ intent: "setExternal", widget: widget.id, key: setting.id, value: next }) as const;
  switch (setting.type) {
    case "toggle":
      return [{ type: "toggle", label: setting.label, on: value === true, run: run(value !== true) }];
    case "choice":
      return [
        {
          type: "choice",
          label: setting.label,
          value: String(value),
          options: setting.options.map((option) => ({ ...option, run: run(option.value) })),
        },
      ];
    default:
      return [];
  }
}

/** The entries of the widget's last line. Those of a program that gave up are greyed: nobody would answer. */
function barMenuOf({ allowed, program, bar }: ExternalWidget): BarMenuEntry[] {
  if (!allowed || bar?.state.kind !== "shown") return [];
  const over = program?.state === "stopped";
  return bar.state.line.menu.map(({ icon, disabled, ...entry }) => ({ ...entry, disabled: disabled || over, ...(icon !== null && { glyph: icon }) }));
}

/** An installed widget as the menus and the bar read any widget. */
function manifestOf(widget: ExternalWidget): WidgetManifest {
  const { bar } = widget;
  const name = plainName(widget.name);
  const glyph = widget.icon ?? BOX;
  const manifest: WidgetManifest<ExternalLineData> = {
    kind: widget.id,
    name,
    description: widget.description,
    glyph,
    source: () => (widget.author ? `Par ${plainName(widget.author)}` : "Widget installé"),
    // Its tile is drawn at its exact size: these only tell the manifest's readers which named sizes fit.
    sizes: [...new Set(widget.sizes.map(widgetSizeOf))],
    menu: () => widget.settings.flatMap((setting) => menuEntry(widget, setting)),
    select: (): ExternalLineData => ({ name, glyph, bar }),
    Component: Nothing,
    ...(bar && {
      Bar: ExternalLine,
      barMenu: () => barMenuOf(widget),
      barHint: bar.hint,
      barHidden: (data: ExternalLineData) => data.bar?.state.kind === "hidden",
    }),
  };
  // As the registry does: manifests of different data share one list.
  return manifest as unknown as WidgetManifest;
}

/**
 * Finds the installed widget of a kind, in error or not. A folder named as one of Berth's own
 * widgets never stands for it.
 * @param snapshot - The state, which lists the installed widgets.
 * @param kind - The kind to look up.
 * @returns The widget, or `undefined` when `kind` is Berth's own or not installed.
 */
export function externalIn(snapshot: Pick<Snapshot, "external">, kind: WidgetKind): ExternalWidget | undefined {
  return manifestFor(kind) ? undefined : snapshot.external.find((widget) => widget.id === kind);
}

/**
 * Finds the manifest of a widget kind, Berth's own or installed.
 * @param snapshot - The state, which lists the installed widgets.
 * @param kind - The kind to look up.
 * @returns Its manifest, or `undefined` when no usable widget has this kind.
 */
export function manifestIn(snapshot: Pick<Snapshot, "external">, kind: WidgetKind): WidgetManifest | undefined {
  const external = externalIn(snapshot, kind);
  return external?.error === null ? manifestOf(external) : manifestFor(kind);
}

/**
 * Every widget that can be placed: Berth's, then the installed ones without error.
 * @param snapshot - The state, which lists the installed widgets.
 * @returns Their manifests.
 */
export function manifestsOf(snapshot: Snapshot): WidgetManifest[] {
  const installed = snapshot.external.filter((widget) => widget.error === null && !manifestFor(widget.id));
  return [...registry, ...installed.map(manifestOf)];
}

/**
 * Every widget that has a line for the top bar: Berth's, then the installed ones without error.
 * @param snapshot - The state, which lists the installed widgets.
 * @returns Their manifests.
 */
export function barManifestsIn(snapshot: Snapshot): WidgetManifest[] {
  return manifestsOf(snapshot).filter((manifest) => manifest.Bar !== undefined);
}

/**
 * The sizes a new tile of a widget may take, smallest first, as the size pill offers them. An
 * installed widget's are its own: its manifest only names the closest of the three drawn ones.
 * @param snapshot - The state, which lists the installed widgets.
 * @param manifest - The widget's manifest.
 * @returns The sizes, in cells.
 */
export function sizesOf(snapshot: Pick<Snapshot, "external">, manifest: WidgetManifest): TileSize[] {
  const external = externalIn(snapshot, manifest.kind);
  if (external) return external.sizes;
  return manifest.sizes.map((size) => {
    const { cols, rows } = cellsOf(size);
    return `${cols}x${rows}` as const;
  });
}
