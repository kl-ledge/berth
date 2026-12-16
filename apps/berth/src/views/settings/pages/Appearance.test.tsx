// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { AVAILABLE_SURFACES } from "../surfaces";
import { Appearance } from "./Appearance";

beforeEach(() => {
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(cleanup);

const card = (name: RegExp) => screen.getByRole("button", { name }) as HTMLButtonElement;

test("the three surfaces can be chosen", () => {
  expect(AVAILABLE_SURFACES).toEqual(["opaque", "translucent", "liquid"]);
  render(<Appearance settings={settingsWith({ surface: "opaque" })} />);
  expect(card(/^Opaque/).getAttribute("aria-pressed")).toBe("true");
  for (const name of [/^Opaque/, /^Translucide/, /^Verre liquide/]) {
    expect(card(name).disabled).toBe(false);
    expect(card(name).textContent).not.toContain("À l'essai sur cette machine");
  }
  fireEvent.click(card(/^Translucide/));
  fireEvent.click(card(/^Verre liquide/));
  fireEvent.click(card(/^Opaque/));
  expect(callsTo("set_surface")).toEqual([{ surface: "translucent" }, { surface: "liquid" }]);
});

test("an available surface sends set_surface", () => {
  render(<Appearance settings={settingsWith({ surface: "liquid" })} />);
  fireEvent.click(card(/^Opaque/));
  expect(callsTo("set_surface")).toEqual([{ surface: "opaque" }]);
});

test("the caption says the surface reaches the top bar too", () => {
  render(<Appearance settings={settingsWith({ surface: "opaque" })} />);
  expect(screen.getByText("S'applique aux widgets et à la barre du haut.")).toBeTruthy();
});

test("the theme is chosen among Auto, Clair and Sombre", () => {
  render(<Appearance settings={settingsWith({ theme: "auto" })} />);
  const group = screen.getByRole("group", { name: "Thème" });
  expect(within(group).getByRole("button", { name: "Auto" }).getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(within(group).getByRole("button", { name: "Clair" }));
  fireEvent.click(within(group).getByRole("button", { name: "Sombre" }));
  expect(callsTo("set_theme")).toEqual([{ theme: "light" }, { theme: "dark" }]);
});

test("a note says the tray icons follow Windows' theme", () => {
  render(<Appearance settings={settingsWith()} />);
  expect(screen.getByText("Les icônes de la zone de notification suivent le thème de Windows.")).toBeTruthy();
});
