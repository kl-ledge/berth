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
  expect(screen.getByText("La hauteur de la barre et de son contenu.")).toBeTruthy();
  expect(slider().getAttribute("min")).toBe("75");
  expect(slider().getAttribute("max")).toBe("150");
  expect(slider().getAttribute("step")).toBe("5");
  expect(screen.getByText("100 %")).toBeTruthy();
  fireEvent.change(slider(), { target: { value: "150" } });
  expect(screen.getByText("150 %")).toBeTruthy();
  await act(async () => void (await vi.advanceTimersByTimeAsync(150)));
  expect(callsTo("set_bar_pct")).toEqual([{ pct: 150 }]);
});
