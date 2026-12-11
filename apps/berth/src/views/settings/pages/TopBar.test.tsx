// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { TopBar } from "./TopBar";

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const slider = () => screen.getByRole("slider", { name: "Taille" });

test("top bar size slider sends set_bar_pct with steps of 5 from 75 to 150", async () => {
  render(<TopBar settings={settingsWith({ barPct: 100 })} />);
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Barre du haut");
  expect(screen.getByText("La hauteur de la barre, et les widgets affichés en son centre.")).toBeTruthy();
  expect(slider().getAttribute("min")).toBe("75");
  expect(slider().getAttribute("max")).toBe("150");
  expect(slider().getAttribute("step")).toBe("5");
  expect(screen.getByText("100 %")).toBeTruthy();
  fireEvent.change(slider(), { target: { value: "150" } });
  expect(screen.getByText("150 %")).toBeTruthy();
  await act(async () => void (await vi.advanceTimersByTimeAsync(150)));
  expect(callsTo("set_bar_pct")).toEqual([{ pct: 150 }]);
});

const switchOf = (name: string) => screen.getByRole("switch", { name: `${name} dans la barre` });

test("one switch per widget with a bar view, the chosen ones first in bar order", () => {
  render(<TopBar settings={settingsWith({ barWidgets: ["network", "music"] })} />);
  const names = screen.getAllByRole("switch").map((s) => s.getAttribute("aria-label"));
  expect(names).toEqual(["Réseau dans la barre", "Musique dans la barre", "Système dans la barre", "Avions dans la barre"]);
  expect(switchOf("Réseau").getAttribute("aria-checked")).toBe("true");
  expect(switchOf("Système").getAttribute("aria-checked")).toBe("false");
  expect(screen.getByText("Dans la barre, en position 1 sur 2")).toBeTruthy();
});

test("switching a widget on adds it at the end, off takes it out", () => {
  render(<TopBar settings={settingsWith({ barWidgets: ["music"] })} />);
  fireEvent.click(switchOf("Système"));
  fireEvent.click(switchOf("Musique"));
  expect(callsTo("set_bar_widgets")).toEqual([{ kinds: ["music", "system"] }, { kinds: [] }]);
});

test("the arrows move a widget one place and stop at the ends", () => {
  render(<TopBar settings={settingsWith({ barWidgets: ["music", "aircraft", "system"] })} />);
  const left = (name: string) => screen.getByRole("button", { name: `Placer ${name} plus à gauche` }) as HTMLButtonElement;
  const right = (name: string) => screen.getByRole("button", { name: `Placer ${name} plus à droite` }) as HTMLButtonElement;
  expect(left("Musique").disabled).toBe(true);
  expect(right("Système").disabled).toBe(true);
  expect(screen.queryByRole("button", { name: "Placer Réseau plus à gauche" })).toBeNull();
  fireEvent.click(left("Avions"));
  fireEvent.click(right("Musique"));
  expect(callsTo("set_bar_widgets")).toEqual([{ kinds: ["aircraft", "music", "system"] }, { kinds: ["aircraft", "music", "system"] }]);
});
