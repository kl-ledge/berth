// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith, snapshot } from "../testing";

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

/** The state without an installed widget. */
const own = (changes: Parameters<typeof settingsWith>[0]) => ({ ...snapshot, external: [], settings: settingsWith(changes) });
const slider = () => screen.getByRole("slider", { name: "Taille" });

test("top bar size slider sends set_bar_pct with steps of 5 from 75 to 150", async () => {
  render(<TopBar snapshot={own({ barPct: 100 })} />);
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
  render(<TopBar snapshot={own({ barWidgets: ["network", "music"] })} />);
  const names = screen.getAllByRole("switch").map((s) => s.getAttribute("aria-label"));
  expect(names).toEqual([
    "Réseau dans la barre",
    "Musique dans la barre",
    "Système dans la barre",
    "Avions dans la barre",
    "Mercedes dans la barre",
    "Ledge dans la barre",
    "Missions OpenRig dans la barre",
  ]);
  expect(switchOf("Réseau").getAttribute("aria-checked")).toBe("true");
  expect(switchOf("Système").getAttribute("aria-checked")).toBe("false");
  expect(screen.getByText("Dans la barre, en position 1 sur 2")).toBeTruthy();
});

test("switching a widget on adds it at the end, off takes it out", () => {
  render(<TopBar snapshot={own({ barWidgets: ["music"] })} />);
  fireEvent.click(switchOf("Système"));
  fireEvent.click(switchOf("Musique"));
  expect(callsTo("set_bar_widgets")).toEqual([{ kinds: ["music", "system"] }, { kinds: [] }]);
});

test("no arrows: the order is changed in the bar", () => {
  render(<TopBar snapshot={own({ barWidgets: ["music", "aircraft", "system"] })} />);
  expect(screen.queryAllByRole("button", { name: /Placer .* plus à (gauche|droite)/ })).toEqual([]);
  expect(screen.getByText("L'ordre se change dans la barre : clic sur un widget, puis Modifier la barre…")).toBeTruthy();
});

test("the installed widgets with a line come after Berth's, those in error do not", () => {
  render(<TopBar snapshot={{ ...snapshot, settings: settingsWith({ barWidgets: ["music", "countdown", snapshot.external[1]!.id] }) }} />);
  const names = screen.getAllByRole("switch").map((s) => s.getAttribute("aria-label"));
  expect(names.slice(0, 3)).toEqual(["Musique dans la barre", "Compte à rebours dans la barre", "Système dans la barre"]);
  expect(names).toHaveLength(8);
  expect(screen.getByText("Dans la barre, en position 2 sur 2")).toBeTruthy();
  fireEvent.click(switchOf("Compte à rebours"));
  expect(callsTo("set_bar_widgets")).toEqual([{ kinds: ["music", snapshot.external[1]!.id] }]);
});

test("the memory an installed widget takes is told with the list, only when one can go in the bar", () => {
  const cost = "Le premier widget importé dans la barre prend environ 50 Mo de mémoire, chacun des suivants environ 30 Mo.";
  const list = () => screen.getByRole("group", { name: "Widgets de la barre" });
  const told = () => document.getElementById(list().getAttribute("aria-describedby") ?? "")?.textContent;
  render(<TopBar snapshot={snapshot} />);
  expect(told()).toBe(cost);
  expect(list().contains(switchOf("Compte à rebours"))).toBe(true);
  cleanup();
  render(<TopBar snapshot={{ ...snapshot, external: snapshot.external.map((widget) => ({ ...widget, bar: null })) }} />);
  expect(told()).toBeUndefined();
  expect(screen.queryByText(cost)).toBeNull();
});
