// @vitest-environment jsdom
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { ARROW, LedgeBar, ledgeBarMenu } from "./LedgeBar";
import { ledgeManifest } from "./manifest";
import type { LedgeData, LedgeSession } from "./parse";

const now = new Date("2026-12-19T15:00:00Z");
const session = (name: string, status: LedgeSession["status"], question: string | null = null): LedgeSession => ({
  id: `local:${name.toLowerCase()}`,
  name,
  tool: "claude",
  project: "Berth",
  status,
  question,
  since: "2026-12-19T14:56:00Z",
});
const nova = session("Nova", "waiting", "Fusionner feat/lot-4 ?");
const iris = session("Iris", "waiting", "Option A ou B ?");
const ok = (sessions: LedgeSession[]): LedgeData => ({ state: "ok", sessions });

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test("shows the oldest wait and how many more", () => {
  render(<LedgeBar data={ok([nova, iris, session("Otto", "working")])} now={now} />);
  expect(screen.getByText("Nova")).toBeTruthy();
  expect(screen.getByText("Fusionner feat/lot-4 ?")).toBeTruthy();
  expect(screen.getByText("+1")).toBeTruthy();
});

test("calm and offline lines", () => {
  const calm = render(<LedgeBar data={ok([session("Otto", "working"), session("Max", "working"), session("Lu", "idle")])} now={now} />);
  expect(screen.getByText("2")).toBeTruthy();
  expect(screen.getByText("au travail")).toBeTruthy();
  calm.unmount();
  const resting = render(<LedgeBar data={ok([session("Lu", "idle"), session("Bix", "idle"), session("Max", "idle")])} now={now} />);
  expect(screen.getByText("3")).toBeTruthy();
  expect(screen.getByText("au repos")).toBeTruthy();
  resting.unmount();
  render(<LedgeBar data={{ state: "offline", sessions: [] }} now={now} />);
  expect(screen.getByText("Ledge ne répond pas")).toBeTruthy();
});

test("absent_bar_is_hidden", () => {
  expect(ledgeManifest.barHidden!({ state: "absent", sessions: [] })).toBe(true);
  expect(ledgeManifest.barHidden!({ state: "ok", sessions: [] })).toBe(false);
  expect(ledgeManifest.barHidden!({ state: "offline", sessions: [] })).toBe(false);
});

test("the menu lists each wait then opens Ledge", () => {
  expect(ledgeBarMenu(ok([nova, iris]))).toEqual([
    { label: "Nova · Fusionner feat/lot-4 ?", action: "open", payload: { id: "local:nova" }, glyph: ARROW },
    { label: "Iris · Option A ou B ?", action: "open", payload: { id: "local:iris" }, glyph: ARROW },
    { label: "Ouvrir Ledge", action: "open-app" },
  ]);
  expect(ledgeBarMenu(null)).toEqual([]);
  expect(ledgeBarMenu({ state: "offline", sessions: [] })).toEqual([{ label: "Ouvrir Ledge", action: "open-app" }]);
});

const frame = () => screen.getByRole("group", { name: "Ledge" });

test("flashes once for a new wait, not for the same ones", () => {
  vi.useFakeTimers();
  const { rerender } = render(<LedgeBar data={ok([nova])} now={now} />);
  expect(frame().classList.contains("ledge-flash")).toBe(false);
  rerender(<LedgeBar data={ok([nova, iris])} now={now} />);
  expect(frame().classList.contains("ledge-flash")).toBe(true);
  act(() => void vi.advanceTimersByTime(300));
  expect(frame().classList.contains("ledge-flash")).toBe(false);
  rerender(<LedgeBar data={ok([{ ...nova }, { ...iris }])} now={now} />);
  expect(frame().classList.contains("ledge-flash")).toBe(false);
});

test("a wait gone within the flash does not leave it on", () => {
  vi.useFakeTimers();
  const { rerender } = render(<LedgeBar data={ok([nova])} now={now} />);
  rerender(<LedgeBar data={ok([nova, iris])} now={now} />);
  expect(frame().classList.contains("ledge-flash")).toBe(true);
  act(() => void vi.advanceTimersByTime(100));
  rerender(<LedgeBar data={ok([nova])} now={now} />);
  act(() => void vi.advanceTimersByTime(300));
  expect(frame().classList.contains("ledge-flash")).toBe(false);
  rerender(<LedgeBar data={ok([nova, iris])} now={now} />);
  act(() => void vi.advanceTimersByTime(100));
  rerender(<LedgeBar data={{ state: "offline", sessions: [] }} now={now} />);
  act(() => void vi.advanceTimersByTime(300));
  rerender(<LedgeBar data={ok([])} now={now} />);
  expect(frame().classList.contains("ledge-flash")).toBe(false);
});

test("nothing flashes under reduced motion", () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const { rerender } = render(<LedgeBar data={ok([nova])} now={now} />);
  rerender(<LedgeBar data={ok([nova, iris])} now={now} />);
  expect(frame().classList.contains("ledge-flash")).toBe(false);
});

test("the count of other waits is marked as filled with the accent", () => {
  render(<LedgeBar data={ok([nova, iris])} now={now} />);
  expect(screen.getByText("+1").className).toBe("berth-filled");
});
