// @vitest-environment jsdom
import { cleanup, fireEvent, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import { barWidgetsOf } from "./BarWidgets";
import { renderBar, resetFake, sentBy } from "./testing";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

/** Answers `get_snapshot` with the fixture's bar, these bar widgets and this media state. */
function snapshotWith(barWidgets: string[], media: unknown = null) {
  const base = invoke.getMockImplementation();
  invoke.mockImplementation((name: string, args?: unknown) => {
    if (name !== "get_snapshot") return base?.(name, args);
    return Promise.resolve({ ...fixture, settings: { ...fixture.settings, barWidgets }, media });
  });
}

beforeEach(() => resetFake(invoke));
afterEach(cleanup);

test("the chosen widgets are side by side, in the settings' order, between the two groups", async () => {
  snapshotWith(["network", "music", "system"]);
  await renderBar();
  const group = screen.getByRole("group", { name: "Widgets de la barre" });
  expect(group.classList.contains("berth-bar-widgets")).toBe(true);
  expect(document.querySelector(".berth-bar")?.getAttribute("data-widgets")).toBe("on");
  const names = within(group)
    .getAllByRole("group")
    .map((item) => item.getAttribute("aria-label"));
  expect(names).toEqual(["Réseau", "Musique", "Système"]);
  expect(group.querySelectorAll(".berth-bar-rule")).toHaveLength(2);
});

test("no widget chosen, no group", async () => {
  snapshotWith([]);
  await renderBar();
  expect(screen.queryByRole("group", { name: "Widgets de la barre" })).toBeNull();
  expect(document.querySelector(".berth-bar")?.hasAttribute("data-widgets")).toBe(false);
});

test("the music in the bar sends play/pause", async () => {
  snapshotWith(["music"], { title: "Titre", artist: "Artiste", playing: false, positionMs: 0, durationMs: 1, artId: null });
  await renderBar();
  fireEvent.click(screen.getByRole("button", { name: "Lecture" }));
  expect(sentBy(invoke)).toContainEqual(["media_command", { action: "playPause" }]);
});

test("kinds unknown to this build, or without a bar view, are skipped", () => {
  expect(barWidgetsOf(["music", "later-widget", "clock", "network"]).map((manifest) => manifest.kind)).toEqual(["music", "network"]);
});
