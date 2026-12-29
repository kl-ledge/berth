// @vitest-environment jsdom
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext, type WidgetActions } from "./actions";
import { AircraftBar } from "./aircraft/AircraftBar";
import type { AircraftView, Plane } from "./aircraft/parse";
import { musicManifest } from "./music/manifest";
import { MusicBar } from "./music/MusicBar";
import { NetworkBar } from "./network/NetworkBar";
import { SystemBar } from "./system/SystemBar";

afterEach(cleanup);

const NOW = new Date(2026, 11, 11, 10, 0);

test("music shows its cover, title and artist, and no button", async () => {
  const mediaArt = vi.fn(() => Promise.resolve("data:image/png;base64,AAAA"));
  const actions = { mediaArt } as unknown as WidgetActions;
  const { container } = render(
    <WidgetActionsContext.Provider value={actions}>
      <MusicBar data={{ title: "Titre", artist: "Artiste", playing: true, positionMs: 0, durationMs: 1, artId: "art-1" }} now={NOW} />
    </WidgetActionsContext.Provider>,
  );
  expect(screen.getByText("Titre · Artiste")).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
  expect(mediaArt).toHaveBeenCalledWith("art-1");
  await waitFor(() => expect(container.querySelector('img[src="data:image/png;base64,AAAA"]')).not.toBeNull());
});

test("music without a cover shows a placeholder square", () => {
  render(<MusicBar data={{ title: "Titre", artist: "", playing: false, positionMs: 0, durationMs: 1, artId: null }} now={NOW} />);
  expect(screen.getByText("Titre")).toBeTruthy();
  expect(screen.getByTestId("bar-art-placeholder")).toBeTruthy();
});

test("music shows the Netflix icon in place of the missing cover", () => {
  render(<MusicBar data={{ title: "Netflix", artist: "", playing: true, positionMs: 0, durationMs: 1, artId: null }} now={NOW} />);
  expect(screen.getByTestId("netflix-icon")).toBeTruthy();
  expect(screen.queryByTestId("bar-art-placeholder")).toBeNull();
});

test("music without a session draws nothing, and the manifest hides it from the bar", () => {
  const { container } = render(<MusicBar data={null} now={NOW} />);
  expect(container.firstChild).toBeNull();
  expect(musicManifest.barHidden?.(null)).toBe(true);
  expect(musicManifest.barHidden?.({ title: "T", artist: "A", playing: false, positionMs: 0, durationMs: 1, artId: null })).toBe(false);
});

test("network shows both rates, or offline", () => {
  const data = { link: "wifi" as const, name: "Maison", down: 12_400_000, up: 310_000, downHistory: [], upHistory: [] };
  const { unmount } = render(<NetworkBar data={data} now={NOW} />);
  expect(screen.getByText("↓ 12,4 Mo/s")).toBeTruthy();
  expect(screen.getByText("↑ 310,0 Ko/s")).toBeTruthy();
  unmount();
  render(<NetworkBar data={{ ...data, link: "offline" }} now={NOW} />);
  expect(screen.getByText("Hors ligne")).toBeTruthy();
});

test("system shows CPU, GPU and memory, amber from 90 %", () => {
  const { unmount } = render(
    <SystemBar data={{ cpu: 95.4, cpuHistory: [], gpu: 91.6, gpuHistory: [], memUsed: 4e9, memTotal: 16e9, disks: [] }} now={NOW} />,
  );
  const cpu = screen.getByText("95 %");
  expect(cpu.style.color).toBe("var(--warning)");
  const gpu = screen.getByText("92 %");
  expect(gpu.style.color).toBe("var(--warning)");
  const mem = screen.getByText("25 %");
  expect(mem.style.color).toBe("");
  unmount();
  render(<SystemBar data={{ cpu: 12, cpuHistory: [], gpu: null, gpuHistory: [], memUsed: 4e9, memTotal: 16e9, disks: [] }} now={NOW} />);
  expect(screen.getByText("…")).toBeTruthy();
});

const plane = (callsign: string, distanceKm: number): Plane => ({
  callsign,
  airline: null,
  origin: "Bruxelles",
  destination: "Rome",
  altitudeM: 9000,
  speedKmh: 800,
  track: 90,
  distanceKm,
  bearing: 0,
});

test("aircraft shows the count and the nearest flight", () => {
  render(<AircraftBar data={{ state: "ready", radiusKm: 10, total: 3, aircraft: [plane("FAR1", 8), plane("NEAR2", 2)] }} now={NOW} />);
  expect(screen.getByText("3 avions")).toBeTruthy();
  expect(screen.getByText("NEAR2 · Bruxelles → Rome")).toBeTruthy();
});

test("aircraft has one short line for an empty sky and the other states", () => {
  const cases: [AircraftView, string][] = [
    [{ state: "ready", radiusKm: 10, total: 0, aircraft: [] }, "Aucun avion"],
    [{ state: "unset" }, "Position à choisir"],
    [{ state: "loading" }, "…"],
    [{ state: "unavailable", retryAtMs: NOW.getTime() + 90_000 }, "Indisponible, nouvel essai dans 2 min"],
  ];
  for (const [data, text] of cases) {
    const { unmount } = render(<AircraftBar data={data} now={NOW} />);
    expect(screen.getByText(text)).toBeTruthy();
    unmount();
  }
});
