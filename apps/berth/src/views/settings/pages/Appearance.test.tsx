// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke, settingsWith, snapshot } from "../testing";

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

test("the accent is chosen among the swatches and sends set_accent", () => {
  render(<Appearance settings={settingsWith({ accent: "coral" })} />);
  const group = screen.getByRole("radiogroup", { name: "Couleur d'accent" });
  expect(within(group).getByRole("radio", { name: "Corail" }).getAttribute("aria-checked")).toBe("true");
  fireEvent.click(within(group).getByRole("radio", { name: "Sauge" }));
  expect(callsTo("set_accent")).toEqual([{ accent: "sage" }]);
});

test("the Windows swatch shows Windows' accent whatever accent is chosen", () => {
  const swatch = () => within(screen.getByRole("radiogroup", { name: "Couleur d'accent" })).getByRole("radio", { name: "Windows" }) as HTMLElement;
  const { unmount } = render(<Appearance settings={settingsWith({ accent: "coral" })} systemAccent="#c21c14" />);
  expect(swatch().style.getPropertyValue("--swatch")).toBe("#c21c14");
  unmount();
  // Windows gave no palette: the page's own blue.
  render(<Appearance settings={settingsWith({ accent: "coral" })} systemAccent={null} />);
  expect(swatch().style.getPropertyValue("--swatch")).toBe("#0078d4");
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

test("the glass slider sends set_glass_pct and says what its ends mean", () => {
  vi.useFakeTimers();
  try {
    render(<Appearance settings={settingsWith({ surface: "liquid", glassPct: 100 })} />);
    const slider = screen.getByRole("slider", { name: "Transparence" }) as HTMLInputElement;
    expect([slider.min, slider.max, slider.step, slider.value, slider.disabled]).toEqual(["0", "100", "5", "100", false]);
    expect(screen.getByText("Opaque", { selector: ".berth-range-ends span" })).toBeTruthy();
    expect(screen.getByText("Comme aujourd'hui")).toBeTruthy();
    fireEvent.change(slider, { target: { value: "60" } });
    vi.advanceTimersByTime(200);
    expect(callsTo("set_glass_pct")).toEqual([{ pct: 60 }]);
  } finally {
    vi.useRealTimers();
  }
});

test("the glass slider is disabled under Opaque, its value kept", () => {
  render(<Appearance settings={settingsWith({ surface: "opaque", glassPct: 40 })} />);
  const slider = screen.getByRole("slider", { name: "Transparence" }) as HTMLInputElement;
  expect(slider.disabled).toBe(true);
  expect(slider.value).toBe("40");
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
