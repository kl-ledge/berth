// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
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
