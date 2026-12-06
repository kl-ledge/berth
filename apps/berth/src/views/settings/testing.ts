import { vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { SettingsView, Snapshot } from "../../lib/snapshot";

/** The blessed snapshot fixture, typed. */
export const snapshot = fixture as Snapshot;

/**
 * The fixture's settings with `changes` applied.
 * @param changes - Fields to override.
 * @returns A settings view for a page under test.
 */
export function settingsWith(changes: Partial<SettingsView> = {}): SettingsView {
  return { ...snapshot.settings, ...changes };
}

/** The mocked `invoke`; each test file routes `@tauri-apps/api/core` to it. */
export const invoke = vi.fn();

/**
 * The calls made to command `name`, as their argument objects.
 * @param name - A command name.
 * @returns Its calls, oldest first.
 */
export function callsTo(name: string): unknown[] {
  return invoke.mock.calls.filter((call) => call[0] === name).map((call) => call[1]);
}
