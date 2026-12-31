import { WidgetActionsContext, type Snapshot, type WidgetActions, type WidgetManifest } from "@berth/widgets";
import { Fragment, useEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type ReactNode } from "react";
import { intents } from "../../lib/ipc";
import { externalIn, manifestIn } from "../../lib/manifests";
import { motionLevel } from "../../lib/motion";
import type { ExternalWidget, PanelTarget } from "../../lib/snapshot";
import { useNow } from "../../lib/useNow";
import { WidgetBoundary } from "../widget/WidgetBoundary";
import { BarChips } from "./edit/BarChips";
import { lineWords } from "./ExternalLine";
import { sameTarget, type BarPanelState } from "./useBarPanel";

/**
 * What a widget in the bar may ask of the app. It is not a tile, so it has no tile id to
 * bind a source action to: `send` is refused.
 */
const ACTIONS: WidgetActions = {
  openWidgetSettings: () => {
    void intents.openSettings("topbar").catch((error: unknown) => console.error("open_settings failed", error));
  },
  mediaCommand: (action) => {
    void intents.mediaCommand(action).catch((error: unknown) => console.error("media_command failed", error));
  },
  mediaArt: (artId) => intents.mediaArt(artId),
  send: () => Promise.reject(new Error("a bar widget has no tile to send from")),
};

/**
 * The manifests of the widgets chosen for the bar that have a bar view, in bar order. A kind
 * that is not known, uninstalled or in error, or one without a bar view, is skipped.
 * @param snapshot - The snapshot the bar renders.
 * @returns The manifests to show.
 */
export function barWidgetsOf(snapshot: Snapshot): WidgetManifest[] {
  return snapshot.settings.barWidgets
    .map((kind) => manifestIn(snapshot, kind))
    .filter((manifest): manifest is WidgetManifest => manifest?.Bar !== undefined);
}

/** One widget the bar shows, with the data its `select` gave. */
interface Shown {
  manifest: WidgetManifest;
  data: unknown;
}

/**
 * The widgets the bar shows now: those of `barWidgetsOf`, in order, without the ones
 * whose `barHidden` says they have nothing to show (music with nothing playing), and
 * without one whose `select` throws, which would only leave a stray separator.
 * @param snapshot - The snapshot the bar renders.
 * @returns The widgets and their data.
 */
export function shownBarWidgets(snapshot: Snapshot): Shown[] {
  const shown: Shown[] = [];
  for (const manifest of barWidgetsOf(snapshot)) {
    try {
      const data = manifest.select(snapshot);
      if (!manifest.barHidden?.(data)) shown.push({ manifest, data });
    } catch (error) {
      console.error("bar widget failed", error);
    }
  }
  return shown;
}

/** How long an installed widget's line flashes, in ms, as Ledge's; externalLine.css has the same. */
const FLASH_MS = 300;

/**
 * The installed widgets whose line flashes now: those whose count grew since the last snapshot, for
 * 300 ms. Kept above the lines, so that one that comes back from nothing flashes, and a bar that
 * opens does not. None unless « Animations » is on in full.
 * @param snapshot - The snapshot the bar renders.
 * @returns Their kinds.
 */
function useFlashes({ external }: Snapshot): ReadonlySet<string> {
  const [flashing, setFlashing] = useState<ReadonlySet<string>>(new Set());
  const seen = useRef<ReadonlyMap<string, number>>(new Map());
  const timers = useRef(new Map<string, ReturnType<typeof setTimeout>>());
  useEffect(() => {
    const running = timers.current;
    return () => running.forEach(clearTimeout);
  }, []);
  useEffect(() => {
    const before = seen.current;
    // A widget in error has no count, but Rust keeps it: the last one stays for its return.
    seen.current = new Map([...before, ...external.flatMap(({ id, bar }) => (bar ? [[id, bar.flashes] as const] : []))]);
    if (motionLevel() !== "full") return;
    const grown = [...seen.current].filter(([id, count]) => count > (before.get(id) ?? Infinity)).map(([id]) => id);
    if (grown.length === 0) return;
    setFlashing((now) => new Set([...now, ...grown]));
    for (const id of grown) {
      clearTimeout(timers.current.get(id));
      const stop = () => setFlashing((now) => new Set([...now].filter((other) => other !== id)));
      timers.current.set(id, setTimeout(stop, FLASH_MS));
    }
  }, [external]);
  return flashing;
}

/**
 * The widgets chosen for the top bar that have something to show, side by side in the
 * settings' order and separated by a thin rule, between the two groups of the bar. A
 * widget that throws while it renders disappears from the bar alone. Nothing is drawn
 * when none is shown. Each widget is a menu button: a click (or ↓) opens its menu under it
 * ({@link BarWidgetButton}). While « Modifier la barre » hangs from this bar, the group is
 * the editor's zone of chips instead ({@link BarChips}).
 * @param props - `snapshot`, the snapshot the bar renders; `editing`, whether the bar's
 * editor is open under this bar; `zoom`, the strip's zoom; `panel`, the bar's panel.
 * @returns The group, or nothing.
 */
export function BarWidgets({ snapshot, editing, zoom, panel }: { snapshot: Snapshot; editing: boolean; zoom: number; panel: BarPanelState }) {
  const flashing = useFlashes(snapshot);
  if (editing) {
    return (
      <WidgetActionsContext.Provider value={ACTIONS}>
        <BarChips snapshot={snapshot} zoom={zoom} />
      </WidgetActionsContext.Provider>
    );
  }
  return <ShownWidgets snapshot={snapshot} panel={panel} flashing={flashing} />;
}

/**
 * One widget of the bar as a menu button: a click opens its menu under the button's left
 * edge, or closes it when it is the open one; ↓ opens it with the first item focused, as
 * the clock does. Pressed while its menu is open.
 * @param props - `manifest`, the widget's; `panel`, the bar's panel; `external`, the same when it is an installed one; `flash`, whether its line flashes; `children`, its bar view.
 * @returns The button.
 */
function BarWidgetButton({
  manifest,
  panel,
  external,
  flash,
  children,
}: {
  manifest: WidgetManifest;
  panel: BarPanelState;
  external: ExternalWidget | undefined;
  flash: boolean;
  children: ReactNode;
}) {
  const target: PanelTarget = { kind: "barWidget", widget: manifest.kind };
  const toggle = (event: MouseEvent<HTMLButtonElement>) => {
    // A click from the keyboard (Enter, Space) has no pointer position: detail 0.
    panel.toggle(target, event.currentTarget.getBoundingClientRect().left, event.detail === 0);
  };
  const onKeyDown = (event: KeyboardEvent<HTMLButtonElement>) => {
    if (event.key !== "ArrowDown") return;
    event.preventDefault();
    panel.show(target, event.currentTarget.getBoundingClientRect().left, true);
  };
  return (
    <button
      type="button"
      className="bb berth-bar-widget"
      aria-haspopup="menu"
      aria-expanded={sameTarget(panel.open, target)}
      aria-label={manifest.name}
      aria-description={lineWords(external?.bar)}
      data-external={external ? "" : undefined}
      data-flash={flash ? "" : undefined}
      onClick={toggle}
      onKeyDown={onKeyDown}
    >
      {children}
    </button>
  );
}

/**
 * The bar's widgets out of edit mode, see {@link BarWidgets}.
 * @param props - `snapshot`, the snapshot the bar renders; `panel`, the bar's panel; `flashing`, the installed widgets whose line flashes.
 * @returns The group, or nothing.
 */
function ShownWidgets({ snapshot, panel, flashing }: { snapshot: Snapshot; panel: BarPanelState; flashing: ReadonlySet<string> }) {
  const now = useNow();
  const shown = shownBarWidgets(snapshot);
  if (shown.length === 0) return null;
  return (
    <WidgetActionsContext.Provider value={ACTIONS}>
      <div className="berth-bar-widgets" role="group" aria-label="Widgets de la barre">
        {shown.map(({ manifest, data }, index) => {
          const Bar = manifest.Bar;
          return (
            <Fragment key={manifest.kind}>
              {index > 0 ? <span className="berth-bar-rule" aria-hidden="true" /> : null}
              <WidgetBoundary fallback={null}>
                <BarWidgetButton manifest={manifest} panel={panel} external={externalIn(snapshot, manifest.kind)} flash={flashing.has(manifest.kind)}>
                  {Bar ? <Bar data={data} now={now} /> : null}
                </BarWidgetButton>
              </WidgetBoundary>
            </Fragment>
          );
        })}
      </div>
    </WidgetActionsContext.Provider>
  );
}
