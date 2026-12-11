// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext, type WidgetActions } from "./actions";
import { AircraftBar } from "./aircraft/AircraftBar";
import type { AircraftView, Plane } from "./aircraft/parse";
import { MusicBar } from "./music/MusicBar";
import { NetworkBar } from "./network/NetworkBar";
import { SystemBar } from "./system/SystemBar";

afterEach(cleanup);

const NOW = new Date(2026, 11, 11, 10, 0);

test("music shows title and artist, and its button sends play/pause", () => {
  const mediaCommand = vi.fn();
  const actions = { mediaCommand } as unknown as WidgetActions;
  render(
    <WidgetActionsContext.Provider value={actions}>
      <MusicBar data={{ title: "Titre", artist: "Artiste", playing: true, positionMs: 0, durationMs: 1, artId: null }} now={NOW} />
    </WidgetActionsContext.Provider>,
  );
  expect(screen.getByText("Titre · Artiste")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Pause" }));
  expect(mediaCommand).toHaveBeenCalledWith("playPause");
});

test("music without a session says so, its button off", () => {
  render(<MusicBar data={null} now={NOW} />);
  expect(screen.getByText("Rien en lecture")).toBeTruthy();
  expect((screen.getByRole("button", { name: "Lecture" }) as HTMLButtonElement).disabled).toBe(true);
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

test("system shows CPU and memory, amber from 90 %", () => {
  render(<SystemBar data={{ cpu: 95.4, cpuHistory: [], memUsed: 4e9, memTotal: 16e9, disks: [] }} now={NOW} />);
  const cpu = screen.getByText("95 %");
  expect(cpu.style.color).toBe("var(--warning)");
  const mem = screen.getByText("25 %");
  expect(mem.style.color).toBe("");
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
