// @vitest-environment jsdom
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { ARROW } from "../ledge/LedgeBar";
import { missionsManifest } from "./manifest";
import { MissionsBar, missionsBarMenu } from "./MissionsBar";
import type { MissionCard, MissionCounts, MissionsData, MissionsState } from "./parse";

const now = new Date("2026-12-23T19:12:00Z");
const card = (id: string, title: string, kind: MissionCard["kind"] = "question", column: MissionCard["column"] = "mine"): MissionCard => ({
  id,
  column,
  kind,
  title,
  seat: "dev-rust",
  since: "2026-12-23T19:06:00Z",
  text: null,
  news: false,
});
const bug = card("qitem-bug", "Bug de veille du panneau", "permission");
const widget = card("qitem-widget", "Widget Missions OpenRig");
const release = card("qitem-release", "Release v0.23.0", "team_choice");
const zero: MissionCounts = { mine: 0, waiting: 0, running: 0, delivered: 0 };
const ok = (cards: MissionCard[], counts: Partial<MissionCounts> = {}): MissionsData => ({
  state: "ok",
  partial: false,
  counts: { ...zero, mine: cards.filter((c) => c.column === "mine").length, ...counts },
  cards,
});
const only = (state: MissionsState): MissionsData => ({ state, partial: false, counts: zero, cards: [] });

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const flag = () => screen.getByRole("group", { name: "Missions OpenRig" }).querySelector("svg")!;

test("shows the oldest « À toi » card, its kind and +N from the counts", () => {
  render(<MissionsBar data={ok([bug, widget, release], { mine: 3 })} now={now} />);
  expect(screen.getByText("Bug de veille du panneau")).toBeTruthy();
  expect(screen.getByText("Autorisation")).toBeTruthy();
  expect(screen.getByText("+2")).toBeTruthy();
  expect(flag().getAttribute("stroke")).toBe("var(--at-coral)");
  expect(flag().querySelector("path")?.getAttribute("d")).toBe("M5 21V4M5 4h12l-2.5 4L17 12H5");
});

test("+N counts every « À toi » card, not only the published ones; none for one", () => {
  const many = render(<MissionsBar data={ok([bug], { mine: 20 })} now={now} />);
  expect(screen.getByText("+19")).toBeTruthy();
  many.unmount();
  render(<MissionsBar data={ok([bug])} now={now} />);
  expect(screen.queryByText(/^\+/)).toBeNull();
});

test("the calm lines, singular and plural, with a grey flag", () => {
  const running = render(<MissionsBar data={ok([], { running: 4, waiting: 2 })} now={now} />);
  expect(screen.getByText("4")).toBeTruthy();
  expect(screen.getByText("missions en cours")).toBeTruthy();
  expect(flag().getAttribute("stroke")).toBe("var(--at-ink2)");
  running.unmount();
  const one = render(<MissionsBar data={ok([], { running: 1 })} now={now} />);
  expect(screen.getByText("mission en cours")).toBeTruthy();
  one.unmount();
  const waiting = render(<MissionsBar data={ok([], { waiting: 2 })} now={now} />);
  expect(screen.getByText("missions en attente")).toBeTruthy();
  waiting.unmount();
  const none = render(<MissionsBar data={ok([])} now={now} />);
  expect(screen.getByText("Aucune mission")).toBeTruthy();
  none.unmount();
  render(<MissionsBar data={null} now={now} />);
  expect(screen.getByText("…")).toBeTruthy();
});

test("each other state shows its title", () => {
  const titles: [MissionsState, string][] = [
    ["offline", "Ledge ne répond pas"],
    ["outdated", "Mettre Ledge à jour"],
    ["stopped", "OpenRig ne tourne pas"],
    ["unreachable", "OpenRig injoignable"],
  ];
  for (const [state, text] of titles) {
    const view = render(<MissionsBar data={only(state)} now={now} />);
    expect(screen.getByText(text)).toBeTruthy();
    view.unmount();
  }
});

test("the bar hides the widget only when Ledge is absent", () => {
  expect(missionsManifest.barHidden!(only("absent"))).toBe(true);
  for (const state of ["ok", "offline", "outdated", "stopped", "unreachable"] as const) expect(missionsManifest.barHidden!(only(state))).toBe(false);
  expect(missionsManifest.barHidden!(null)).toBe(false);
});

test("the menu per state", () => {
  const board = { label: "Ouvrir les missions", action: "open-board" };
  const app = { label: "Ouvrir Ledge", action: "open-app" };
  expect(missionsBarMenu(ok([bug, widget, release, card("w", "Spec", "unclaimed", "waiting")]))).toEqual([
    { label: "Bug de veille du panneau · Autorisation", action: "open", payload: { id: "qitem-bug" }, glyph: ARROW },
    { label: "Widget Missions OpenRig · Question", action: "open", payload: { id: "qitem-widget" }, glyph: ARROW },
    { label: "Release v0.23.0 · Choix d’équipe", action: "open", payload: { id: "qitem-release" }, glyph: ARROW },
    board,
  ]);
  expect(missionsBarMenu(ok([]))).toEqual([board]);
  expect(missionsBarMenu(only("stopped"))).toEqual([board]);
  expect(missionsBarMenu(only("unreachable"))).toEqual([board]);
  expect(missionsBarMenu(only("offline"))).toEqual([app]);
  expect(missionsBarMenu(only("outdated"))).toEqual([app]);
  expect(missionsBarMenu(only("absent"))).toEqual([]);
  expect(missionsBarMenu(null)).toEqual([]);
});

test("the menu has at most 8 cards", () => {
  const cards = Array.from({ length: 10 }, (_, i) => card(`q${i}`, `Mission ${i}`));
  expect(missionsBarMenu(ok(cards)).filter((e) => e.action === "open")).toHaveLength(8);
});

const frame = () => screen.getByRole("group", { name: "Missions OpenRig" });
const lit = () => frame().classList.contains("missions-flash");

test("flashes once for a new « À toi » card, not for the same ones nor for others", () => {
  vi.useFakeTimers();
  const { rerender } = render(<MissionsBar data={ok([bug])} now={now} />);
  expect(lit()).toBe(false);
  rerender(<MissionsBar data={ok([bug, widget])} now={now} />);
  expect(lit()).toBe(true);
  act(() => void vi.advanceTimersByTime(300));
  expect(lit()).toBe(false);
  rerender(<MissionsBar data={ok([{ ...bug }, { ...widget }])} now={now} />);
  expect(lit()).toBe(false);
  rerender(<MissionsBar data={ok([bug, widget, card("r", "En cours", "working", "running")])} now={now} />);
  expect(lit()).toBe(false);
});

test("nothing flashes under reduced motion", () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const { rerender } = render(<MissionsBar data={ok([bug])} now={now} />);
  rerender(<MissionsBar data={ok([bug, widget])} now={now} />);
  expect(lit()).toBe(false);
});

test("the manifest", () => {
  expect(missionsManifest.kind).toBe("ledge-missions");
  expect(missionsManifest.name).toBe("Missions OpenRig");
  expect(missionsManifest.barHint).toBe("Le tableau Missions de Ledge");
  expect(missionsManifest.sizes).toEqual(["small", "wide", "large"]);
  expect(missionsManifest.source({} as never)).toBe("Daemon Ledge (WSL)");
});

test("the count of other cards is marked as filled with the accent", () => {
  render(<MissionsBar data={ok([bug, widget, release])} now={now} />);
  expect(screen.getByText("+2").className).toBe("berth-filled");
});
