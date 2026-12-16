// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Swatches } from "./Swatches";

beforeEach(() => {
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});
afterEach(cleanup);

const view = (accent: "coral" | "sage" | "custom" = "coral") => <Swatches accent={accent} custom="#2040c0" />;

test("one radio per choice, named in French, the current one checked", () => {
  render(view("sage"));
  const radios = screen.getAllByRole("radio");
  expect(radios.map((r) => r.getAttribute("aria-label"))).toEqual(["Corail", "Ambre", "Sauge", "Bleu", "Lavande", "Windows", "Personnalisée"]);
  expect(radios.map((r) => r.getAttribute("title"))).toEqual(radios.map((r) => r.getAttribute("aria-label")));
  expect(screen.getByRole("radio", { name: "Sauge" }).getAttribute("aria-checked")).toBe("true");
  expect(screen.getByRole("radio", { name: "Corail" }).getAttribute("aria-checked")).toBe("false");
});

test("clicking a swatch sends set_accent", () => {
  render(view());
  fireEvent.click(screen.getByRole("radio", { name: "Lavande" }));
  expect(callsTo("set_accent")).toEqual([{ accent: "lavender" }]);
});

test("arrows move the choice and Space selects it", () => {
  render(view());
  const coral = screen.getByRole("radio", { name: "Corail" });
  coral.focus();
  fireEvent.keyDown(coral, { key: "ArrowRight" });
  expect(document.activeElement).toBe(screen.getByRole("radio", { name: "Ambre" }));
  expect(callsTo("set_accent")).toEqual([]);
  fireEvent.keyDown(document.activeElement as Element, { key: " " });
  expect(callsTo("set_accent")).toEqual([{ accent: "amber" }]);
  fireEvent.keyDown(document.activeElement as Element, { key: "ArrowLeft" });
  fireEvent.keyDown(document.activeElement as Element, { key: "ArrowLeft" });
  expect(document.activeElement).toBe(screen.getByRole("radio", { name: "Personnalisée" }));
});

test("the custom swatch shows the stored colour, opens no native dialog, and selects the free colour", () => {
  const { container } = render(view());
  const swatch = screen.getByRole("radio", { name: "Personnalisée" }) as HTMLElement;
  expect(swatch.style.getPropertyValue("--swatch")).toBe("#2040c0");
  expect(container.querySelector('input[type="color"]')).toBeNull();
  fireEvent.click(swatch);
  expect(callsTo("set_accent")).toEqual([{ accent: "custom" }]);
  expect(callsTo("set_accent_custom")).toEqual([]);
});

test("each swatch wears the colour of the worn theme's pair, Windows' too", () => {
  const windows = { light: "#c21c14", dark: "#f38064" };
  document.documentElement.dataset.theme = "dark";
  render(<Swatches accent="coral" custom="#2040c0" windows={windows} />);
  const colour = (name: string) => (screen.getByRole("radio", { name }) as HTMLElement).style.getPropertyValue("--swatch");
  expect(colour("Corail")).toBe("#f27a63");
  expect(colour("Bleu")).toBe("#7aa2f7");
  expect(colour("Windows")).toBe("#f38064");
  cleanup();
  document.documentElement.dataset.theme = "light";
  render(<Swatches accent="coral" custom="#2040c0" windows={windows} />);
  expect(colour("Corail")).toBe("#d6543d");
  expect(colour("Windows")).toBe("#c21c14");
  delete document.documentElement.dataset.theme;
});
