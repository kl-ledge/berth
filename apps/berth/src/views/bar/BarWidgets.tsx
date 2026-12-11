import { manifestFor, WidgetActionsContext, type Snapshot, type WidgetActions, type WidgetManifest } from "@berth/widgets";
import { Fragment } from "react";
import { intents } from "../../lib/ipc";
import { useNow } from "../../lib/useNow";
import { WidgetBoundary } from "../widget/WidgetBoundary";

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
 * The manifests of `kinds` that have a bar view, in the order given; a kind this build
 * does not know, or one without a bar view, is skipped.
 * @param kinds - The settings' `barWidgets`.
 * @returns The manifests to show.
 */
export function barWidgetsOf(kinds: readonly string[]): WidgetManifest[] {
  return kinds.map((kind) => manifestFor(kind)).filter((manifest): manifest is WidgetManifest => manifest?.Bar !== undefined);
}

/** Runs the manifest's `select` and renders its bar view, both under the boundary. */
function BarWidget({ manifest, snapshot, now }: { manifest: WidgetManifest; snapshot: Snapshot; now: Date }) {
  const Bar = manifest.Bar;
  return Bar ? <Bar data={manifest.select(snapshot)} now={now} /> : null;
}

/**
 * The widgets chosen for the top bar, side by side in the settings' order and separated
 * by a thin rule, centred on the bar. A widget that throws disappears from the bar
 * alone. Nothing is drawn when none is chosen.
 * @param props - `snapshot`, the snapshot the bar renders.
 * @returns The centred group, or nothing.
 */
export function BarWidgets({ snapshot }: { snapshot: Snapshot }) {
  const now = useNow();
  const manifests = barWidgetsOf(snapshot.settings.barWidgets);
  if (manifests.length === 0) return null;
  return (
    <WidgetActionsContext.Provider value={ACTIONS}>
      <div className="berth-bar-widgets" role="group" aria-label="Widgets de la barre">
        {manifests.map((manifest, index) => (
          <Fragment key={manifest.kind}>
            {index > 0 ? <span className="berth-bar-rule" aria-hidden="true" /> : null}
            <WidgetBoundary fallback={null}>
              <BarWidget manifest={manifest} snapshot={snapshot} now={now} />
            </WidgetBoundary>
          </Fragment>
        ))}
      </div>
    </WidgetActionsContext.Provider>
  );
}
