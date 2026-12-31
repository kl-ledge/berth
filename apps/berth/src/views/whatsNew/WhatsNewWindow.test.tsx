// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Motion } from "../../lib/snapshot";
import { callsTo, invoke, snapshot } from "../settings/testing";
import type { Notes } from "./notes";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../settings/testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => undefined) }));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

const { loadNotes } = vi.hoisted(() => ({ loadNotes: vi.fn<(version: string) => Promise<Notes | null>>() }));
vi.mock("./notes", async (importOriginal) => ({ ...(await importOriginal<typeof import("./notes")>()), loadNotes }));

import { App } from "../../App";
import { WhatsNewWindow } from "./WhatsNewWindow";

const NOTES: Record<string, Notes> = {
  "0.18.0": { version: "0.18.0", poster: 0, features: [{ title: "Les dossiers du dock", text: "Un dossier s'ouvre en éventail." }] },
  "0.17.0": {
    version: "0.17.0",
    video: "0.17.0.webm",
    poster: 1.6,
    features: [{ title: "Le widget Mercedes", text: "La batterie de ta Mercedes." }],
  },
};

/** Answers `get_snapshot` with the fixture at Motion `motion`. */
function withMotion(motion: Motion) {
  invoke.mockImplementation((cmd: string) =>
    Promise.resolve(cmd === "get_snapshot" ? { ...snapshot, settings: { ...snapshot.settings, motion } } : undefined),
  );
}

beforeEach(() => {
  // Windows asks for no reduced motion: « Comme Windows » resolves to full.
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => {}, removeEventListener: () => {} }));
  vi.spyOn(HTMLMediaElement.prototype, "play").mockImplementation(function (this: HTMLMediaElement) {
    this.dispatchEvent(new Event("play"));
    return Promise.resolve();
  });
  vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(function (this: HTMLMediaElement) {
    this.dispatchEvent(new Event("pause"));
  });
  invoke.mockReset();
  withMotion("system");
  loadNotes.mockReset();
  loadNotes.mockImplementation((version) => Promise.resolve(NOTES[version] ?? null));
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

it("titles the window with the installed version", async () => {
  render(<WhatsNewWindow installed="0.17.3" versions={["0.17.0"]} video="0.17.0" />);
  expect(screen.getByRole("heading", { level: 1, name: "Quoi de neuf dans Berth 0.17.3" })).toBeTruthy();
  await screen.findByText("Le widget Mercedes");
  expect(screen.getByText("À revoir dans Réglages › À propos.")).toBeTruthy();
});

it("shows no version heading with one version, one per version with several", async () => {
  const { unmount } = render(<WhatsNewWindow installed="0.17.3" versions={["0.17.0"]} video={null} />);
  await screen.findByText("Le widget Mercedes");
  expect(screen.queryByRole("heading", { level: 2 })).toBeNull();
  unmount();

  render(<WhatsNewWindow installed="0.18.1" versions={["0.18.0", "0.17.0"]} video={null} />);
  await screen.findByText("Le widget Mercedes");
  expect(screen.getAllByRole("heading", { level: 2 }).map((h) => h.textContent)).toEqual(["Berth 0.18.0", "Berth 0.17.0"]);
});

it("autoplays and loops under full motion", async () => {
  const { container } = render(<WhatsNewWindow installed="0.17.3" versions={["0.17.0"]} video="0.17.0" />);
  await waitFor(() => expect(container.querySelector("video")).not.toBeNull());
  const video = container.querySelector("video") as HTMLVideoElement;
  expect(video.autoplay).toBe(true);
  expect(video.loop).toBe(true);
  expect(video.muted).toBe(true);
  expect(video.getAttribute("src")).toBe("/whats-new/0.17.0.webm");
  expect(screen.queryByRole("button", { name: "Lire" })).toBeNull();
  expect(screen.getByText("0:00 / 0:00")).toBeTruthy();
});

it("shows the poster and « Lire » under reduced motion", async () => {
  withMotion("reduced");
  const { container } = render(<WhatsNewWindow installed="0.17.3" versions={["0.17.0"]} video="0.17.0" />);
  await waitFor(() => expect(container.querySelector("video")).not.toBeNull());
  const video = container.querySelector("video") as HTMLVideoElement;
  expect(video.autoplay).toBe(false);
  Object.defineProperty(video, "duration", { configurable: true, value: 25 });
  fireEvent.loadedMetadata(video);
  expect(video.currentTime).toBe(1.6);
  const lire = screen.getByRole("button", { name: "Lire" });
  expect(screen.getByRole("button", { name: "Lire la vidéo" })).toBeTruthy();
  fireEvent.click(lire);
  expect(HTMLMediaElement.prototype.play).toHaveBeenCalled();
  expect(screen.queryByRole("button", { name: "Lire" })).toBeNull();
  expect(screen.getByRole("button", { name: "Mettre la vidéo en pause" })).toBeTruthy();
});

it("shows the time and the progress as the video plays", async () => {
  const { container } = render(<WhatsNewWindow installed="0.17.3" versions={["0.17.0"]} video="0.17.0" />);
  await waitFor(() => expect(container.querySelector("video")).not.toBeNull());
  const video = container.querySelector("video") as HTMLVideoElement;
  Object.defineProperty(video, "duration", { configurable: true, value: 25 });
  Object.defineProperty(video, "currentTime", { configurable: true, value: 7.4, writable: true });
  fireEvent.timeUpdate(video);
  expect(screen.getByText("0:07 / 0:25")).toBeTruthy();
  expect(screen.getByRole("progressbar").getAttribute("aria-valuenow")).toBe("30");
});

it("has no video without one", async () => {
  const { container } = render(<WhatsNewWindow installed="0.17.3" versions={["0.17.0"]} video={null} />);
  await screen.findByText("Le widget Mercedes");
  expect(container.querySelector("video")).toBeNull();
  expect(screen.queryByRole("button", { name: "Lire la vidéo" })).toBeNull();
});

it("closes on Escape, ×, and Continuer", async () => {
  render(<WhatsNewWindow installed="0.17.3" versions={["0.17.0"]} video={null} />);
  await screen.findByText("Le widget Mercedes");
  fireEvent.keyDown(document, { key: "Escape" });
  fireEvent.click(screen.getByRole("button", { name: "Fermer" }));
  fireEvent.click(screen.getByRole("button", { name: "Continuer" }));
  expect(callsTo("close_whats_new")).toHaveLength(3);
});

it("stops listening for Escape once closed", async () => {
  const { unmount } = render(<WhatsNewWindow installed="0.17.3" versions={["0.17.0"]} video={null} />);
  await screen.findByText("Le widget Mercedes");
  unmount();
  fireEvent.keyDown(document, { key: "Escape" });
  expect(callsTo("close_whats_new")).toHaveLength(0);
});

it("puts the focus on the card", () => {
  const { container } = render(<WhatsNewWindow installed="0.17.3" versions={["0.17.0"]} video={null} />);
  expect(document.activeElement).toBe(container.querySelector(".berth-wn"));
});

it("skips a notes file that fails to load", async () => {
  loadNotes.mockImplementation((version) => Promise.resolve(version === "0.17.0" ? null : NOTES[version]!));
  const { container } = render(<WhatsNewWindow installed="0.18.1" versions={["0.18.0", "0.17.0"]} video="0.17.0" />);
  await screen.findByText("Les dossiers du dock");
  expect(screen.queryByText("Le widget Mercedes")).toBeNull();
  expect(container.querySelector("video")).toBeNull();
  expect(screen.getByRole("button", { name: "Continuer" })).toBeTruthy();
});

const settle = () => act(async () => void (await new Promise((done) => setTimeout(done, 0))));

it("is ready once its notes are there", async () => {
  let give: (notes: Notes | null) => void = () => {};
  loadNotes.mockReturnValue(new Promise((done) => (give = done)));
  render(<WhatsNewWindow installed="0.18.0" versions={["0.18.0"]} video={null} />);
  await settle();
  expect(callsTo("window_ready")).toHaveLength(0);
  give(NOTES["0.18.0"] ?? null);
  await settle();
  expect(callsTo("window_ready")).toHaveLength(1);
});

it("is ready even when its notes fail to load", async () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  loadNotes.mockRejectedValue(new Error("no notes"));
  render(<WhatsNewWindow installed="0.18.0" versions={["0.18.0"]} video={null} />);
  await settle();
  expect(callsTo("window_ready")).toHaveLength(1);
});

it("never says it is ready at its closed address, without parameters", async () => {
  window.history.replaceState(null, "", "?view=whats-new");
  render(<App />);
  await settle();
  expect(callsTo("window_ready")).toHaveLength(0);
  window.history.replaceState(null, "", "/");
});
