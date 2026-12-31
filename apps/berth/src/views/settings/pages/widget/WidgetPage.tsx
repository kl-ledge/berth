import { plainName } from "../../../../lib/plainName";
import { useEffect, useEffectEvent } from "react";
import { manifestFor } from "@berth/widgets";
import { BOX, manifestIn } from "../../../../lib/manifests";
import type { ExternalWidget, Snapshot } from "../../../../lib/snapshot";
import { Group } from "../../controls/Group";
import { externalId } from "../../jump";
import { Aircraft } from "../Aircraft";
import { ExternalSettings, NothingToSet } from "../ExternalSettings";
import { Lol } from "../Lol";
import { Mercedes } from "../Mercedes";
import { useInstaller } from "../useInstaller";
import { Weather } from "../Weather";
import { AboutWidget } from "./AboutWidget";
import { Display } from "./Display";
import { Preview } from "./Preview";
import { Section } from "./Section";
import "./widgetPage.css";

/** The settings of the widget: an installed one's as it declares them, or the form of one of Berth's. */
function Settings({ kind, external, snapshot, lit }: { kind: string; external: ExternalWidget | undefined; snapshot: Snapshot; lit: boolean }) {
  if (external) return <ExternalSettings widget={external} target={lit} />;
  const { settings } = snapshot;
  switch (kind) {
    case "weather":
      return <Weather settings={settings} target={lit} />;
    case "aircraft":
      return <Aircraft settings={settings} target={lit} />;
    case "lol":
      return <Lol settings={settings} target={lit} />;
    case "mercedes":
      return <Mercedes settings={settings} widget={snapshot.widgets["mercedes"]} target={lit} />;
    default:
      return (
        <Group target={lit}>
          <NothingToSet />
        </Group>
      );
  }
}

/** Berth's widgets with a form of their own below. */
const WITH_FORM: readonly string[] = ["weather", "aircraft", "lol", "mercedes"];

/** Whether the page has something to set now. */
function hasSettings(kind: string, external: ExternalWidget | undefined): boolean {
  if (!external) return WITH_FORM.includes(kind);
  return external.settings.some(({ id }) => !external.hidden.includes(id));
}

/** Props of {@link WidgetPage}. */
export interface WidgetPageProps {
  /** One of Berth's kinds, or an installed widget's `externalPage`. */
  kind: string;
  /** The state. */
  snapshot: Snapshot;
  /** Whether a jump asked for the widget's settings: their card is the one lit. */
  lit?: boolean;
  /** Counts the jumps that asked to allow the widget: each opens the question, if there is one. */
  allow?: number;
  /** Goes back to the list. */
  onBack: () => void;
}

/**
 * The page of one widget, under Widgets (docs/mockups/berth-widget-page.html): what it looks
 * like, where it is shown, its settings and, for an installed one, what it is. A folder in error
 * only says why, and can be uninstalled.
 * @param props - See {@link WidgetPageProps}.
 * @returns The page, or `null` when there is no such widget.
 */
export function WidgetPage({ kind, snapshot, lit = false, allow = 0, onBack }: WidgetPageProps) {
  const id = externalId(kind);
  const external = id === undefined ? undefined : snapshot.external.find((widget) => widget.id === id);
  const manifest = id === undefined ? manifestFor(kind) : manifestIn(snapshot, id);
  const about = external ?? manifest;
  const installer = useInstaller(snapshot.external);
  const ask = useEffectEvent(() => {
    if (external) installer.allow(external);
  });
  useEffect(() => {
    if (allow > 0) ask();
  }, [allow]);
  if (!about || (id !== undefined && !external)) return null;
  const usable = external?.error == null && manifest;
  return (
    <>
      <button type="button" className="berth-wp-back" onClick={onBack}>
        <svg className="berth-chev" aria-hidden="true" viewBox="0 0 24 24">
          <path d="M15 5l-7 7 7 7" />
        </svg>
        Widgets
      </button>
      <header className="berth-wp-head" data-tauri-drag-region>
        <span className="berth-xw-chip berth-wp-chip">
          <svg aria-hidden="true" width="24" height="24" viewBox="0 0 24 24">
            <path d={external ? (external.icon ?? BOX) : manifest?.glyph} />
          </svg>
        </span>
        <div>
          <h1>{external ? plainName(external.name) : about.name}</h1>
          {about.description && <p>{about.description}</p>}
        </div>
      </header>
      {usable && <Preview manifest={usable} external={external} snapshot={snapshot} onAllow={() => external && installer.allow(external)} />}
      <div className="berth-set-body">
        {usable && (
          <>
            <Display widget={kind} manifest={usable} snapshot={snapshot} />
            <Section title="Réglages" name="settings" subtitle={hasSettings(kind, external) ? "Ils valent pour toutes ses tuiles." : undefined}>
              <Settings kind={kind} external={external} snapshot={snapshot} lit={lit} />
            </Section>
          </>
        )}
        {external &&
          (usable ? (
            <Section title="À propos de ce widget">
              <AboutWidget widget={external} snapshot={snapshot} installer={installer} />
            </Section>
          ) : (
            <AboutWidget widget={external} snapshot={snapshot} installer={installer} />
          ))}
      </div>
      {installer.dialog}
    </>
  );
}
