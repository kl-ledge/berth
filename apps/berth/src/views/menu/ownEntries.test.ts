import { manifestFor, type WidgetManifest } from "@berth/widgets";
import { beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { SettingsView, Snapshot } from "../../lib/snapshot";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

import { ownEntries, runMenuIntent } from "./ownEntries";

/** The fixture with `settings` changes and top-level `changes` applied. */
function snapshotWith(settings: Partial<SettingsView> = {}, changes: Partial<Snapshot> = {}): Snapshot {
  const base = fixture as Snapshot;
  return { ...base, ...changes, settings: { ...base.settings, ...settings } };
}

/** The registry's manifest of `kind`, which the tests know exists. */
const manifest = (kind: string) => manifestFor(kind) as WidgetManifest;

beforeEach(() => {
  invoke.mockReset();
  invoke.mockResolvedValue(undefined);
});

test("a widget with a bar view gets « Afficher dans la barre » last", () => {
  const off = ownEntries(manifest("system"), snapshotWith({ barWidgets: ["music"] }));
  expect(off[off.length - 1]).toEqual({
    type: "toggle",
    label: "Afficher dans la barre",
    on: false,
    run: { intent: "setBarWidgets", kinds: ["music", "system"] },
  });
  const on = ownEntries(manifest("system"), snapshotWith({ barWidgets: ["system", "music"] }));
  expect(on[on.length - 1]).toEqual({
    type: "toggle",
    label: "Afficher dans la barre",
    on: true,
    run: { intent: "setBarWidgets", kinds: ["music"] },
  });
});

test("a widget without a bar view gets no bar toggle", () => {
  const entries = ownEntries(manifest("weather"), snapshotWith());
  expect(entries.map((entry) => entry.label)).toEqual(["Changer de ville…"]);
});

test("music keeps its three rows before the toggle", () => {
  const entries = ownEntries(manifest("music"), snapshotWith());
  expect(entries.map((entry) => entry.label)).toEqual(["Lecture", "Piste suivante", "Piste précédente", "Afficher dans la barre"]);
});

test("runMenuIntent sends each intent with the command's own arguments", async () => {
  await runMenuIntent({ intent: "mediaCommand", action: "next" });
  await runMenuIntent({ intent: "setLolQueue", queue: "flex" });
  await runMenuIntent({ intent: "openSettings", page: "aircraft" });
  await runMenuIntent({ intent: "setBarWidgets", kinds: ["music"] });
  expect(invoke.mock.calls).toEqual([
    ["media_command", { action: "next" }],
    ["set_lol_queue", { queue: "flex" }],
    ["open_settings", { page: "aircraft", highlight: true }],
    ["set_bar_widgets", { kinds: ["music"] }],
  ]);
});
