// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith, snapshot } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Appearance } from "./Appearance";

beforeEach(() => {
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});

afterEach(cleanup);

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

test("the accent is chosen among the swatches and sends set_accent", () => {
  render(<Appearance settings={settingsWith({ accent: "coral" })} />);
  const group = screen.getByRole("radiogroup", { name: "Couleur d'accent" });
  expect(within(group).getByRole("radio", { name: "Corail" }).getAttribute("aria-checked")).toBe("true");
  fireEvent.click(within(group).getByRole("radio", { name: "Sauge" }));
  expect(callsTo("set_accent")).toEqual([{ accent: "sage" }]);
});

test("the Windows swatch shows Windows' accent whatever accent is chosen", () => {
  const swatch = () => within(screen.getByRole("radiogroup", { name: "Couleur d'accent" })).getByRole("radio", { name: "Windows" }) as HTMLElement;
  const { unmount } = render(<Appearance settings={settingsWith({ accent: "coral" })} systemAccent={{ light: "#c21c14", dark: "#f38064" }} />);
  expect(swatch().style.getPropertyValue("--swatch")).toBe("#c21c14");
  unmount();
  // Windows gave no palette: the page's own blue.
  render(<Appearance settings={settingsWith({ accent: "coral" })} systemAccent={null} />);
  expect(swatch().style.getPropertyValue("--swatch")).toBe("#0078d4");
});

test("the free colour picker is on the page, with no native colour dialog", () => {
  const { container } = render(<Appearance settings={settingsWith({ accent: "coral", accentCustom: "#2040c0" })} />);
  expect(screen.getByRole("slider", { name: "Saturation et luminosité" })).toBeTruthy();
  expect(screen.getByRole("slider", { name: "Teinte" })).toBeTruthy();
  expect((screen.getByRole("textbox", { name: "Code couleur" }) as HTMLInputElement).value).toBe("#2040c0");
  expect(container.querySelector('input[type="color"]')).toBeNull();
});

test("a note says so when the current theme's accent was adjusted", () => {
  const base = snapshot.appearance.accent;
  document.documentElement.dataset.theme = "light";
  const adjusted = { ...base, light: { ...base.light, adjusted: true }, dark: { ...base.dark, adjusted: false } };
  const { unmount } = render(<Appearance settings={settingsWith({ accent: "custom" })} accent={adjusted} />);
  expect(screen.getByText("Ajustée pour rester lisible")).toBeTruthy();
  unmount();
  render(<Appearance settings={settingsWith({ accent: "custom" })} accent={base} />);
  expect(screen.queryByText("Ajustée pour rester lisible")).toBeNull();
});

test("the animations segments send set_motion, and the current one is pressed", () => {
  render(<Appearance settings={settingsWith({ motion: "reduced" })} />);
  const group = screen.getByRole("group", { name: "Animations" });
  const labels = Array.from(group.querySelectorAll("button")).map((b) => [b.textContent, b.getAttribute("aria-pressed")]);
  expect(labels).toEqual([
    ["Comme Windows", "false"],
    ["Réduites", "true"],
    ["Aucune", "false"],
  ]);
  fireEvent.click(screen.getByRole("button", { name: "Aucune" }));
  expect(callsTo("set_motion")).toEqual([{ motion: "none" }]);
});

test("the « Transparence » group sits under the colours, and sends its mode and its values", () => {
  const transparency = { mode: "separate", all: 60, topbar: 20, widgets: 20, dock: 0, windows: 45 } as const;
  render(<Appearance settings={settingsWith({ transparency })} />);
  const group = screen.getByRole("group", { name: "Réglage de la transparence" }).closest(".berth-group");
  expect(group?.previousElementSibling?.textContent).toContain("Couleur libre");
  const dock = screen.getByRole("slider", { name: "Dock" });
  fireEvent.pointerDown(dock);
  fireEvent.change(dock, { target: { value: "40" } });
  fireEvent.pointerUp(window);
  expect(callsTo("set_transparency")).toEqual([{ slider: "dock", pct: 40 }]);
  expect(callsTo("set_transparency_mode")).toEqual([]);
  fireEvent.click(screen.getByRole("button", { name: "Ensemble" }));
  expect(callsTo("set_transparency_mode")).toEqual([{ mode: "together" }]);
  expect(callsTo("set_transparency")).toHaveLength(1);
});
