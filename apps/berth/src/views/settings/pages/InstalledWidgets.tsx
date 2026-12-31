import { plainName } from "../../../lib/plainName";
import { useEffect, useEffectEvent, useRef } from "react";
import { BOX } from "../../../lib/manifests";
import type { Snapshot } from "../../../lib/snapshot";
import { externalPage } from "../jump";
import { useInstaller } from "./useInstaller";
import { Section } from "./widget/Section";
import { WidgetRow } from "./widget/WidgetRow";

/** Props of {@link InstalledWidgets}. */
export interface InstalledWidgetsProps {
  /** The state, which lists the installed widgets. */
  snapshot: Snapshot;
  /** Counts the jumps that asked to install a widget: each brings the card into view and asks for a file. */
  install?: number | undefined;
  /** What the card says at first, if anything. */
  said?: string | undefined;
  /** Opens the page of a widget, by its name (see `externalPage`). */
  onOpen: (widget: string) => void;
}

/**
 * The part « Widgets installés » of the Widgets page: the widgets made by others, those that
 * could not be read included, and the button that installs one.
 * @param props - See {@link InstalledWidgetsProps}.
 */
export function InstalledWidgets({ snapshot, install = 0, said: first, onOpen }: InstalledWidgetsProps) {
  const card = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const widgets = snapshot.external;
  const { busy, said, dialog, pick, openFolder } = useInstaller(widgets, first);

  const asked = useEffectEvent(() => {
    card.current?.scrollIntoView({ block: "start" });
    button.current?.focus({ preventScroll: true });
    pick();
  });
  useEffect(() => {
    if (install > 0) asked();
  }, [install]);

  return (
    <div ref={card} className="berth-installed">
      <Section title="Widgets installés" subtitle="Faits par d’autres que Berth. Un dossier par widget.">
        <div className="berth-group">
          {widgets.length === 0 && (
            <div className="berth-row">
              <p className="berth-caption">Aucun widget installé.</p>
            </div>
          )}
          {widgets.map(({ id, name, icon, error, allowed }) => (
            <WidgetRow
              key={id}
              widget={externalPage(id)}
              name={plainName(name)}
              icon={icon ?? BOX}
              error={error}
              waits={!allowed}
              snapshot={snapshot}
              onOpen={onOpen}
            />
          ))}
          <div className="berth-row berth-xw-foot">
            <button ref={button} type="button" className="berth-accent-button" data-install="" aria-disabled={busy} onClick={pick}>
              Installer un widget…
            </button>
            <button type="button" className="berth-button" aria-disabled={busy} onClick={openFolder}>
              Ouvrir le dossier
            </button>
            <span className={said.failed ? "berth-xw-said berth-error" : "berth-xw-said"} role="status">
              {said.text}
            </span>
          </div>
        </div>
      </Section>
      {dialog}
    </div>
  );
}
