// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Dock } from "./Dock";

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const size = () => screen.getByRole("slider", { name: "Taille" });
const gap = () => screen.getByRole("slider", { name: "Espacement" });
const magnify = () => screen.getByRole("switch", { name: "Loupe au survol" });

test("Dock page shows size, spacing and magnification from the snapshot", () => {
  render(<Dock settings={settingsWith({ dockPct: 120, dockGap: 8, dockMagnify: false })} />);
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Dock");
  expect(screen.getByText("Écrans, taille, espacement et loupe.")).toBeTruthy();
  expect([size().getAttribute("min"), size().getAttribute("max"), size().getAttribute("step")]).toEqual(["75", "150", "5"]);
  expect([gap().getAttribute("min"), gap().getAttribute("max")]).toEqual(["4", "24"]);
  expect(screen.getByText("120 %")).toBeTruthy();
  expect(screen.getByText("8 px")).toBeTruthy();
  expect(screen.getByText("Les icônes grossissent sous le pointeur.")).toBeTruthy();
  expect(magnify().getAttribute("aria-checked")).toBe("false");
});

test("committing a range sends set_dock_pct / set_dock_gap", async () => {
  render(<Dock settings={settingsWith({ dockPct: 100, dockGap: 12 })} />);
  fireEvent.change(size(), { target: { value: "130" } });
  fireEvent.change(gap(), { target: { value: "20" } });
  await act(async () => void (await vi.advanceTimersByTimeAsync(150)));
  expect(callsTo("set_dock_pct")).toEqual([{ pct: 130 }]);
  expect(callsTo("set_dock_gap")).toEqual([{ gap: 20 }]);
});

test("the magnification switch sends set_dock_magnify", () => {
  render(<Dock settings={settingsWith({ dockMagnify: true })} />);
  fireEvent.click(magnify());
  expect(callsTo("set_dock_magnify")).toEqual([{ on: false }]);
});

const screensChoice = (name: string) => screen.getByRole("button", { name });

test("the screens choice shows the saved one and sends set_dock_screens", () => {
  render(<Dock settings={settingsWith({ dockScreens: "primary" })} />);
  expect(screen.getByRole("group", { name: "Écrans" })).toBeTruthy();
  expect(screensChoice("Écran principal").getAttribute("aria-pressed")).toBe("true");
  expect(screensChoice("Tous les écrans").getAttribute("aria-pressed")).toBe("false");
  fireEvent.click(screensChoice("Tous les écrans"));
  expect(callsTo("set_dock_screens")).toEqual([{ screens: "all" }]);
});

test("a dock on every screen shows « Tous les écrans » chosen", () => {
  render(<Dock settings={settingsWith({ dockScreens: "all" })} />);
  expect(screensChoice("Tous les écrans").getAttribute("aria-pressed")).toBe("true");
  expect(screensChoice("Écran principal").getAttribute("aria-pressed")).toBe("false");
});
