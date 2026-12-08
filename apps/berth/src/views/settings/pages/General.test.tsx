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
  const { rerender } = render(<General settings={settingsWith({ autostart: true })} hotkey="active" />);
  expect(autostart().getAttribute("aria-checked")).toBe("true");
  fireEvent.click(autostart());
  expect(callsTo("set_autostart")).toEqual([{ on: false }]);
  rerender(<General settings={settingsWith({ autostart: false })} hotkey="active" />);
  expect(autostart().getAttribute("aria-checked")).toBe("false");
  fireEvent.click(autostart());
  expect(callsTo("set_autostart")).toEqual([{ on: false }, { on: true }]);
});

test("says Windows takes over, and quits", () => {
  render(<General settings={settingsWith()} hotkey="active" />);
  expect(screen.getByText("Si Berth s'arrête, même brutalement, la barre des tâches de Windows revient.")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Quitter Berth" }));
  expect(callsTo("quit")).toHaveLength(1);
});

const hotkey = () => screen.getByRole("switch", { name: "Ouvrir la recherche avec Alt+Espace" });
const TAKEN = "Alt+Espace est déjà utilisé par une autre application.";

test("hotkey switch reflects the setting and sends set_search_hotkey", () => {
  render(<General settings={settingsWith({ searchHotkey: true })} hotkey="active" />);
  expect(hotkey().getAttribute("aria-checked")).toBe("true");
  fireEvent.click(hotkey());
  expect(callsTo("set_search_hotkey")).toEqual([{ on: false }]);
});

test("the taken caption shows only when Alt+Espace is taken, the switch staying on", () => {
  const { rerender } = render(<General settings={settingsWith({ searchHotkey: true })} hotkey="active" />);
  expect(screen.queryByText(TAKEN)).toBeNull();
  rerender(<General settings={settingsWith({ searchHotkey: true })} hotkey="taken" />);
  expect(screen.getByText(TAKEN)).toBeTruthy();
  expect(hotkey().getAttribute("aria-checked")).toBe("true");
  expect(document.getElementById(hotkey().getAttribute("aria-describedby") ?? "")?.textContent).toBe(TAKEN);
  rerender(<General settings={settingsWith({ searchHotkey: false })} hotkey="off" />);
  expect(screen.queryByText(TAKEN)).toBeNull();
  expect(hotkey().hasAttribute("aria-describedby")).toBe(false);
});
