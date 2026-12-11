// @vitest-environment jsdom
import { cleanup, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import { barWidgetsOf } from "./BarWidgets";
import { renderBar, resetFake } from "./testing";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

/** A track in the player. */
const PLAYING = { title: "Titre", artist: "Artiste", playing: true, positionMs: 0, durationMs: 1, artId: null };

/** Answers `get_snapshot` with the fixture's bar, these bar widgets and this media state. */
function snapshotWith(barWidgets: string[], media: unknown = null) {
  const base = invoke.getMockImplementation();
  invoke.mockImplementation((name: string, args?: unknown) => {
    if (name === "media_art") return Promise.resolve("data:image/png;base64,AAAA");
    if (name !== "get_snapshot") return base?.(name, args);
    return Promise.resolve({ ...fixture, settings: { ...fixture.settings, barWidgets }, media });
  });
}

beforeEach(() => resetFake(invoke));
afterEach(cleanup);

test("the chosen widgets are side by side, in the settings' order, between the two groups", async () => {
  snapshotWith(["network", "music", "system"], PLAYING);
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

test("music with nothing playing leaves the bar, separator included", async () => {
  snapshotWith(["network", "music", "system"]);
  await renderBar();
  const group = screen.getByRole("group", { name: "Widgets de la barre" });
  const names = within(group)
    .getAllByRole("group")
    .map((item) => item.getAttribute("aria-label"));
  expect(names).toEqual(["Réseau", "Système"]);
  expect(group.querySelectorAll(".berth-bar-rule")).toHaveLength(1);
  expect(screen.queryByText("Rien en lecture")).toBeNull();
});

test("music alone with nothing playing: no group, the bar is as without widgets", async () => {
  snapshotWith(["music"]);
  await renderBar();
  expect(screen.queryByRole("group", { name: "Widgets de la barre" })).toBeNull();
  expect(document.querySelector(".berth-bar")?.hasAttribute("data-widgets")).toBe(false);
});

test("no widget chosen, no group", async () => {
  snapshotWith([]);
  await renderBar();
  expect(screen.queryByRole("group", { name: "Widgets de la barre" })).toBeNull();
  expect(document.querySelector(".berth-bar")?.hasAttribute("data-widgets")).toBe(false);
});

test("the music in the bar shows the cover the app sends, and no button", async () => {
  snapshotWith(["music"], { ...PLAYING, artId: "art-1" });
  const { container } = await renderBar();
  const music = screen.getByRole("group", { name: "Musique" });
  expect(within(music).queryByRole("button")).toBeNull();
  await waitFor(() => expect(container.querySelector(".berth-bar-widgets img")).not.toBeNull());
  expect(invoke).toHaveBeenCalledWith("media_art", { id: "art-1" });
});

test("kinds unknown to this build, or without a bar view, are skipped", () => {
  expect(barWidgetsOf(["music", "later-widget", "clock", "network"]).map((manifest) => manifest.kind)).toEqual(["music", "network"]);
});
