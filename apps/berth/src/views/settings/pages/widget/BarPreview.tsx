import { WidgetActionsContext, type WidgetActions, type WidgetManifest } from "@berth/widgets";
import type { Snapshot } from "../../../../lib/snapshot";
import { WidgetBoundary } from "../../../widget/WidgetBoundary";

/** Props of {@link BarPreview}. */
export interface BarPreviewProps {
  /** The manifest of a widget that has a bar view. */
  manifest: WidgetManifest;
  /** The state its line is drawn from. */
  snapshot: Snapshot;
  /** The current time. */
  now: Date;
}

/** Runs the manifest's `select` and renders its bar view, so that both fall under the boundary. */
function Line({ manifest, snapshot, now }: BarPreviewProps) {
  const { Bar } = manifest;
  const data = manifest.select(snapshot);
  if (!Bar || manifest.barHidden?.(data)) return <span className="berth-row-desc">Rien à montrer pour le moment.</span>;
  return <Bar data={data} now={now} />;
}

/** A previewed widget asks for nothing. */
export const ACTIONS: WidgetActions = {
  openWidgetSettings: () => undefined,
  mediaCommand: () => undefined,
  mediaArt: () => Promise.resolve(null),
  send: () => Promise.resolve(null),
};

/**
 * What a widget shows in the top bar now, on a strip that looks like the bar. Nothing in it can be
 * used, and nothing is added to the bar.
 * @param props - See {@link BarPreviewProps}.
 * @returns The strip.
 */
export function BarPreview({ manifest, snapshot, now }: BarPreviewProps) {
  return (
    <div role="group" aria-label={`Aperçu de ${manifest.name} dans la barre`} className="berth-wp-strip">
      <div inert>
        <WidgetActionsContext.Provider value={ACTIONS}>
          <WidgetBoundary fallback={manifest.name}>
            <Line manifest={manifest} snapshot={snapshot} now={now} />
          </WidgetBoundary>
        </WidgetActionsContext.Provider>
      </div>
    </div>
  );
}
