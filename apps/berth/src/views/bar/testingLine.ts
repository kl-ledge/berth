import type { ExternalBar, ExternalBarLine, ExternalBarPart, ExternalWidget, Snapshot } from "../../lib/snapshot";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";

const countdown = fixture.external[0] as ExternalWidget;

/** A text part, as Rust sends it. */
export const text = (value: string, changes: object = {}): ExternalBarPart => ({
  text: value,
  tone: "normal",
  strong: false,
  shrink: false,
  ...changes,
});

/** A line of `parts`. */
export const line = (parts: ExternalBarPart[], changes: Partial<ExternalBarLine> = {}): ExternalBar["state"] => ({
  kind: "shown",
  line: { parts, title: null, menu: [], ...changes },
});

/** The line « 44 j Vacances ». */
export const VACATION = line([text("44 j", { strong: true }), text("Vacances", { tone: "soft", shrink: true })]);

/** The fixture's countdown, declaring `bar`, with this state. */
export const withBar = (
  state: ExternalBar["state"] = VACATION,
  changes: Partial<ExternalBar> = {},
  widget: Partial<ExternalWidget> = {},
): ExternalWidget => ({
  ...countdown,
  bar: { hint: "Les jours qui restent", state, flashes: 0, attempt: 0, ...changes },
  ...widget,
});

/** A snapshot whose bar holds `barWidgets` and whose installed widgets are `external`. */
export const barSnapshot = (external: ExternalWidget[], barWidgets: string[] = ["network", "countdown", "system"]): Snapshot =>
  ({ ...fixture, external, settings: { ...fixture.settings, barWidgets } }) as unknown as Snapshot;
