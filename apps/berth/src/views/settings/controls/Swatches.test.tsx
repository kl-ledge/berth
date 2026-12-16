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
  expect(radios.map((r) => r.getAttribute("aria-label"))).toEqual([
    "Corail",
    "Ambre",
    "Sauge",
    "Lagon",
    "Bleu",
    "Lavande",
    "Rose",
    "Graphite",
    "Windows",
    "Personnalisée",
  ]);
  expect(radios.map((r) => r.getAttribute("title"))).toEqual(radios.map((r) => r.getAttribute("aria-label")));
  expect(screen.getByRole("radio", { name: "Sauge" }).getAttribute("aria-checked")).toBe("true");
  expect(screen.getByRole("radio", { name: "Corail" }).getAttribute("aria-checked")).toBe("false");
});

test("clicking a swatch sends set_accent", () => {
  render(view());
  fireEvent.click(screen.getByRole("radio", { name: "Lagon" }));
  expect(callsTo("set_accent")).toEqual([{ accent: "lagoon" }]);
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

test("the custom swatch shows the stored colour and a colour input sends set_accent_custom then set_accent custom", async () => {
  const { container } = render(view("custom"));
  const swatch = screen.getByRole("radio", { name: "Personnalisée" }) as HTMLElement;
  expect(swatch.style.getPropertyValue("--swatch")).toBe("#2040c0");
  const input = container.querySelector('input[type="color"]') as HTMLInputElement;
  expect(input.value).toBe("#2040c0");
  fireEvent.change(input, { target: { value: "#10aa55" } });
  await vi.waitFor(() => expect(callsTo("set_accent")).toEqual([{ accent: "custom" }]));
  expect(callsTo("set_accent_custom")).toEqual([{ hex: "#10aa55" }]);
  const order = invoke.mock.calls.map((c) => c[0]);
  expect(order.indexOf("set_accent_custom")).toBeLessThan(order.indexOf("set_accent"));
});

test("each swatch wears the colour of the worn theme's pair", () => {
  document.documentElement.dataset.theme = "dark";
  render(view());
  const colour = (name: string) => (screen.getByRole("radio", { name }) as HTMLElement).style.getPropertyValue("--swatch");
  expect(colour("Corail")).toBe("#f27a63");
  expect(colour("Bleu")).toBe("#7aa2f7");
  cleanup();
  document.documentElement.dataset.theme = "light";
  render(view());
  expect(colour("Corail")).toBe("#d6543d");
  delete document.documentElement.dataset.theme;
});
