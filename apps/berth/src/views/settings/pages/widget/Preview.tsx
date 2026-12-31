import { renderSize, sizeLabel, Tile, tileDimensions, WidgetActionsContext, widgetSizeOf, type TileSize, type WidgetManifest } from "@berth/widgets";
import { useState } from "react";
import type { ExternalWidget, Snapshot } from "../../../../lib/snapshot";
import { sizesOf } from "../../../../lib/manifests";
import { useNow } from "../../../../lib/useNow";
import { WidgetBoundary } from "../../../widget/WidgetBoundary";
import { ACTIONS, BarPreview } from "./BarPreview";
import { InstalledBar } from "./InstalledBar";
import { InstalledPreview } from "../../preview/InstalledPreview";
import { useWindowShown } from "../../preview/useWindowShown";

/** The room of the tile, in logical px (docs/mockups/berth-widget-page.html). */
const ROOM = { width: 560, height: 330 };

/** Runs the manifest's `select` and renders its component, so that both fall under the boundary. */
function Own({ manifest, snapshot, size, now }: { manifest: WidgetManifest; snapshot: Snapshot; size: TileSize; now: Date }) {
  return <manifest.Component size={renderSize(manifest.sizes, widgetSizeOf(size))} data={manifest.select(snapshot)} now={now} />;
}

/** Props of {@link Preview}. */
export interface PreviewProps {
  /** The widget's manifest. */
  manifest: WidgetManifest;
  /** The installed widget, or `undefined` for one of Berth's own. */
  external: ExternalWidget | undefined;
  /** The state: one of Berth's widgets shows the data its tile would. */
  snapshot: Snapshot;
  /** Leads to the question « Autoriser… », for a widget that waits for it. */
  onAllow: () => void;
}

/**
 * What a tile of the widget looks like now, in the size chosen under it, scaled down when it is
 * larger than the stage; or its line in the top bar. Nothing in it can be used, and nothing runs while the window is hidden.
 * @param props - See {@link PreviewProps}.
 */
export function Preview({ manifest, external, snapshot, onAllow }: PreviewProps) {
  const now = useNow();
  const onScreen = useWindowShown();
  const sizes = sizesOf(snapshot, manifest);
  const [chosen, setChosen] = useState<TileSize | "bar" | undefined>(undefined);
  const hasBar = manifest.Bar !== undefined;
  const bar = chosen === "bar" && hasBar;
  const size = chosen !== undefined && chosen !== "bar" && sizes.includes(chosen) ? chosen : sizes[0];
  if (size === undefined) return null;
  const { width, height } = tileDimensions(size);
  const zoom = Math.min(1, ROOM.width / width, ROOM.height / height);
  const range = external?.sizeRange;
  return (
    <div>
      <div className="berth-wp-stage">
        {bar && external ? (
          <InstalledBar widget={external} snapshot={snapshot} now={now} />
        ) : bar ? (
          onScreen && <BarPreview manifest={manifest} snapshot={snapshot} now={now} />
        ) : external ? (
          <InstalledPreview widget={external} size={size} now={now} zoom={zoom} onAllow={onAllow} />
        ) : (
          <div role="group" aria-label={`Aperçu de ${manifest.name}`}>
            <div className="berth-wp-zoom" style={{ zoom }} inert>
              <WidgetActionsContext.Provider value={ACTIONS}>
                {/* Keyed by its size: a widget that failed at one is tried again at another. */}
                {onScreen ? (
                  <WidgetBoundary key={size} fallback={<Tile size={size}>{manifest.name}</Tile>}>
                    <Own manifest={manifest} snapshot={snapshot} size={size} now={now} />
                  </WidgetBoundary>
                ) : (
                  <Tile size={size}>{null}</Tile>
                )}
              </WidgetActionsContext.Provider>
            </div>
          </div>
        )}
      </div>
      <div className="berth-wp-sizes">
        <span className="berth-row-desc">{range ? `Aperçu · de ${sizeLabel(range.min)} à ${sizeLabel(range.max)}` : "Aperçu"}</span>
        <div className="berth-seg" role="group" aria-label="Taille de l’aperçu">
          {sizes.map((offered) => (
            <button key={offered} type="button" aria-pressed={!bar && offered === size} onClick={() => setChosen(offered)}>
              {sizeLabel(offered)}
            </button>
          ))}
          {hasBar && (
            <button type="button" aria-pressed={bar} onClick={() => setChosen("bar")}>
              Barre
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
