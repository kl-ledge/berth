// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { General } from "./General";

beforeEach(() => {
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(cleanup);

const autostart = () => screen.getByRole("switch", { name: "Lancer Berth au démarrage de Windows" });

test("autostart switch reflects the snapshot and sends set_autostart", () => {
  const { rerender } = render(<General settings={settingsWith({ autostart: true })} />);
  expect(autostart().getAttribute("aria-checked")).toBe("true");
  fireEvent.click(autostart());
  expect(callsTo("set_autostart")).toEqual([{ on: false }]);
  rerender(<General settings={settingsWith({ autostart: false })} />);
  expect(autostart().getAttribute("aria-checked")).toBe("false");
  fireEvent.click(autostart());
  expect(callsTo("set_autostart")).toEqual([{ on: false }, { on: true }]);
});

test("says Windows takes over, and quits", () => {
  render(<General settings={settingsWith()} />);
  expect(screen.getByText("Si Berth s'arrête, même brutalement, la barre des tâches de Windows revient.")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Quitter Berth" }));
  expect(callsTo("quit")).toHaveLength(1);
});
