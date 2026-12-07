// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Windows } from "./Windows";

beforeEach(() => {
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(cleanup);

const hides = () => screen.getByRole("switch", { name: "Masquer la barre et le dock en plein écran" });

test("fullscreen switch reflects the snapshot and sends set_fullscreen_hides_bar", () => {
  const { rerender } = render(<Windows settings={settingsWith({ fullscreenHidesBar: true })} />);
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Fenêtres");
  expect(screen.getByText("F11 ou une vidéo en plein écran prennent tout l'écran.")).toBeTruthy();
  expect(hides().getAttribute("aria-checked")).toBe("true");
  fireEvent.click(hides());
  expect(callsTo("set_fullscreen_hides_bar")).toEqual([{ on: false }]);
  rerender(<Windows settings={settingsWith({ fullscreenHidesBar: false })} />);
  expect(hides().getAttribute("aria-checked")).toBe("false");
  fireEvent.click(hides());
  expect(callsTo("set_fullscreen_hides_bar")).toEqual([{ on: false }, { on: true }]);
});

test("Windows page names the bar and the dock", () => {
  render(<Windows settings={settingsWith()} />);
  expect(screen.getByText("Masquer la barre et le dock en plein écran")).toBeTruthy();
});
