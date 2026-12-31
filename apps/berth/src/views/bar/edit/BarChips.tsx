import { type Snapshot, type WidgetManifest } from "@berth/widgets";
import { useEffect, useRef, useState, type CSSProperties } from "react";
import { intents } from "../../../lib/ipc";
import { externalIn, manifestIn } from "../../../lib/manifests";
import { motionLevel as motion } from "../../../lib/motion";
import type { WidgetKind } from "../../../lib/snapshot";
import { useNow } from "../../../lib/useNow";
import { toggled } from "../../settings/pages/barWidgets";
import { WidgetBoundary } from "../../widget/WidgetBoundary";
import { barWidgetsOf } from "../BarWidgets";
import { send } from "../send";
import { keepPlaces, sameOrder, withLeaving } from "./reorder";
import { useChipDrag } from "./useChipDrag";
import { useSlide } from "./useSlide";
import "./edit.css";

/** A chip taken out by ×, still drawn where it was while it shrinks. */
interface Leaving {
  kind: string;
  index: number;
}

/** How long a removed chip stays, in ms, by motion level (`none`: not at all). */
const GONE_MS = { full: 160, reduced: 150 } as const;

/** How long a new chip wears `data-born`, in ms, by motion level (`none`: not at all). */
const BORN_MS = { full: 380, reduced: 150 } as const;

/**
 * The kinds that appeared in `kinds` since the previous render, for the length of their
 * entrance; none on the first render, none under `data-motion="none"`.
 * @param kinds - The chips' kinds from the snapshot.
 * @returns The kinds still arriving.
 */
function useBorn(kinds: readonly string[]): readonly string[] {
  const [seen, setSeen] = useState(kinds);
  const [born, setBorn] = useState<string[]>([]);
  if (!sameOrder(seen, kinds)) {
    setSeen(kinds);
    const fresh = kinds.filter((kind) => !seen.includes(kind));
    const level = motion();
    if (fresh.length > 0 && level !== "none") setBorn((was) => [...was, ...fresh]);
  }
  useEffect(() => {
    if (born.length === 0) return;
    const level = motion();
    const timer = setTimeout(() => setBorn([]), level === "none" ? 0 : BORN_MS[level]);
    return () => clearTimeout(timer);
  }, [born]);
  return born;
}

/** The × of a chip: the mockup's 8 × 8 cross. */
function Cross() {
  return (
    <svg viewBox="0 0 8 8" width="8" height="8" fill="none" stroke="currentColor" strokeWidth="1.3" strokeLinecap="round" aria-hidden="true">
      <path d="M1 1l6 6M7 1L1 7" />
    </svg>
  );
}

/**
 * What a chip holds: the widget's own bar view, or its name when it has nothing to show
 * (music with nothing playing) or fails. An installed widget draws its icon and name by itself.
 * @param props - `manifest`, the widget; `snapshot`, the snapshot the bar renders; `now`, the clock.
 * @returns The chip's content.
 */
function ChipBody({ manifest, snapshot, now }: { manifest: WidgetManifest; snapshot: Snapshot; now: Date }) {
  const name = <span className="berth-chip-name">{manifest.name}</span>;
  const Bar = manifest.Bar;
  let data: unknown;
  try {
    data = manifest.select(snapshot);
  } catch (error) {
    console.error("bar widget failed", error);
    return name;
  }
  if (!Bar || (manifest.barHidden?.(data) && !externalIn(snapshot, manifest.kind))) return name;
  return (
    <WidgetBoundary fallback={name}>
      <Bar data={data} now={now} />
    </WidgetBoundary>
  );
}

/**
 * The bar in edit mode, while « Modifier la barre » hangs from it: the widgets become
 * chips in a dashed zone, hidden ones included. A chip is dragged sideways to reorder (one
 * `set_bar_widgets` on release, none for a drop in place), × takes it out at once and it
 * shrinks where it was, a chip added from the drawer grows in. Pressing the zone keeps the
 * drawer open (`data-keeps-popup`); the rest of the strip closes it. Everything here is
 * local to the editing: the bar goes back to normal as soon as Rust reports the drawer
 * closed, for whatever reason.
 * @param props - `snapshot`, the snapshot the bar renders; `zoom`, the strip's zoom.
 * @returns The zone.
 */
export function BarChips({ snapshot, zoom }: { snapshot: Snapshot; zoom: number }) {
  const now = useNow();
  const zone = useRef<HTMLDivElement>(null);
  const chosen = snapshot.settings.barWidgets;
  const order = barWidgetsOf(snapshot).map((manifest) => manifest.kind);
  const [leaving, setLeaving] = useState<Leaving[]>([]);
  const born = useBorn(order);

  const save = (kinds: string[]) => send("set_bar_widgets", intents.setBarWidgets(kinds as WidgetKind[]));
  const { preview, drag, bind } = useChipDrag({
    order,
    zoom,
    source: snapshot.settings,
    onDrop: (next) => save(keepPlaces(chosen, next)),
  });
  useSlide(zone, preview, drag?.kind ?? null, zoom);

  // The DOM keeps the snapshot's order and flex `order` lays out the preview: a node moved
  // in the DOM would lose the pointer capture of the chip being dragged.
  const drawn = withLeaving(order, leaving);
  const laid = withLeaving(preview, leaving);
  const gone = (kind: string) => setLeaving((was) => was.filter((item) => item.kind !== kind));

  useEffect(() => {
    if (leaving.length === 0) return;
    const level = motion();
    const timer = setTimeout(() => setLeaving([]), level === "none" ? 0 : GONE_MS[level]);
    return () => clearTimeout(timer);
  }, [leaving]);

  const remove = (kind: string) => {
    save(toggled(chosen, kind, false));
    if (motion() === "none") return;
    const index = preview.indexOf(kind);
    setLeaving((was) => [...was.filter((item) => item.kind !== kind), { kind, index }]);
  };

  return (
    <div ref={zone} className="berth-bar-widgets" data-editing="on" data-keeps-popup role="group" aria-label="Widgets de la barre">
      {drag ? <div className="berth-chip-ghost" style={{ left: drag.ghostLeft, width: drag.width }} aria-hidden="true" /> : null}
      {drawn.map((kind) => {
        const manifest = manifestIn(snapshot, kind);
        if (!manifest) return null;
        const isLeaving = leaving.some((item) => item.kind === kind);
        const dragging = drag?.kind === kind;
        return (
          <div
            key={kind}
            className="berth-chip"
            data-kind={kind}
            data-external={externalIn(snapshot, kind) ? "" : undefined}
            data-leaving={isLeaving ? "" : undefined}
            data-born={born.includes(kind) && !isLeaving ? "" : undefined}
            data-dragging={dragging ? "" : undefined}
            style={{ order: laid.indexOf(kind), ...(dragging ? ({ "--dx": `${drag.dx}px` } as CSSProperties) : {}) }}
            onAnimationEnd={(event) => {
              if (event.target === event.currentTarget && isLeaving) gone(kind);
            }}
            {...(isLeaving ? {} : bind(kind))}
          >
            <ChipBody manifest={manifest} snapshot={snapshot} now={now} />
            <button type="button" className="berth-chip-x" aria-label={`Retirer ${manifest.name}`} disabled={isLeaving} onClick={() => remove(kind)}>
              <Cross />
            </button>
          </div>
        );
      })}
    </div>
  );
}
