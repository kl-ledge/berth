// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { ColorPicker } from "./ColorPicker";

beforeEach(() => {
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});
afterEach(cleanup);

const area = () => screen.getByRole("slider", { name: "Saturation et luminosité" });
const hue = () => screen.getByRole("slider", { name: "Teinte" });
const field = () => screen.getByRole("textbox", { name: "Code couleur" }) as HTMLInputElement;
const preview = () => document.querySelector(".berth-accent-preview") as HTMLElement;

/** Gives `element` a box at the origin, as jsdom lays nothing out. */
function box(element: HTMLElement, width: number, height: number) {
  element.getBoundingClientRect = () => ({ left: 0, top: 0, width, height, right: width, bottom: height, x: 0, y: 0, toJSON: () => ({}) });
}

/** Waits for the commit, then checks it went `set_accent_custom` first, once each. */
async function committed(hex: string) {
  await vi.waitFor(() => expect(callsTo("set_accent")).toEqual([{ accent: "custom" }]));
  expect(callsTo("set_accent_custom")).toEqual([{ hex }]);
  const order = invoke.mock.calls.map((c) => c[0]);
  expect(order.indexOf("set_accent_custom")).toBeLessThan(order.indexOf("set_accent"));
}

test("dragging on the saturation and lightness area previews locally and commits once on release", async () => {
  render(<ColorPicker value="#ff0000" selected={false} />);
  expect(preview().style.getPropertyValue("--at-coral")).toBe("");
  box(area(), 200, 100);
  fireEvent.pointerDown(area(), { clientX: 20, clientY: 10, button: 0 });
  fireEvent.pointerMove(window, { clientX: 60, clientY: 30 });
  fireEvent.pointerMove(window, { clientX: 100, clientY: 50 });
  expect(invoke).not.toHaveBeenCalled();
  expect(preview().style.getPropertyValue("--at-coral")).toBe("#804040");
  expect(field().value).toBe("#804040");
  fireEvent.pointerUp(window, { clientX: 100, clientY: 50 });
  await committed("#804040");
  // The gesture is over: moving the pointer again sends nothing.
  fireEvent.pointerMove(window, { clientX: 0, clientY: 0 });
  fireEvent.pointerUp(window);
  expect(callsTo("set_accent_custom")).toHaveLength(1);
});

test("dragging on the hue strip previews locally and commits once on release", async () => {
  render(<ColorPicker value="#ff0000" selected={false} />);
  box(hue(), 200, 12);
  fireEvent.pointerDown(hue(), { clientX: 10, clientY: 6, button: 0 });
  fireEvent.pointerMove(window, { clientX: 50, clientY: 6 });
  expect(invoke).not.toHaveBeenCalled();
  expect(preview().style.getPropertyValue("--at-coral")).toBe("#80ff00");
  fireEvent.pointerUp(window);
  await committed("#80ff00");
});

test("arrows move the area by 1 %, Shift by 10 %, and Enter commits once", async () => {
  render(<ColorPicker value="#ff0000" selected={false} />);
  expect(area().getAttribute("aria-valuetext")).toBe("Saturation 100 %, luminosité 100 %");
  fireEvent.keyDown(area(), { key: "ArrowLeft" });
  expect(area().getAttribute("aria-valuetext")).toBe("Saturation 99 %, luminosité 100 %");
  fireEvent.keyDown(area(), { key: "ArrowDown", shiftKey: true });
  expect(area().getAttribute("aria-valuetext")).toBe("Saturation 99 %, luminosité 90 %");
  expect(invoke).not.toHaveBeenCalled();
  expect(preview().style.getPropertyValue("--at-coral")).toBe("#e60202");
  fireEvent.keyDown(area(), { key: "Enter" });
  await committed("#e60202");
});

test("arrows move the hue by 1 % of the strip, Shift by 10 %", async () => {
  render(<ColorPicker value="#ff0000" selected={false} />);
  expect(hue().getAttribute("aria-valuenow")).toBe("0");
  fireEvent.keyDown(hue(), { key: "ArrowRight" });
  expect(hue().getAttribute("aria-valuenow")).toBe("4");
  fireEvent.keyDown(hue(), { key: "ArrowUp", shiftKey: true });
  expect(hue().getAttribute("aria-valuetext")).toBe("40°");
  fireEvent.keyDown(hue(), { key: "ArrowLeft", shiftKey: true });
  fireEvent.keyDown(hue(), { key: "ArrowLeft", shiftKey: true });
  expect(hue().getAttribute("aria-valuenow")).toBe("0");
  expect(invoke).not.toHaveBeenCalled();
});

test("the code field takes #rrggbb on Enter, and says in French what it expects otherwise", async () => {
  render(<ColorPicker value="#ff0000" selected={false} />);
  fireEvent.change(field(), { target: { value: "#12345" } });
  fireEvent.keyDown(field(), { key: "Enter" });
  expect(field().getAttribute("aria-invalid")).toBe("true");
  expect(screen.getByText("Format attendu : # et six chiffres hexadécimaux, par exemple #d6543d.")).toBeTruthy();
  for (const bad of ["d6543d", "#d6543", "#gg0000", "rouge"]) {
    fireEvent.change(field(), { target: { value: bad } });
    fireEvent.blur(field());
    expect(field().getAttribute("aria-invalid")).toBe("true");
  }
  expect(invoke).not.toHaveBeenCalled();
  fireEvent.change(field(), { target: { value: "#10AA55" } });
  expect(preview().style.getPropertyValue("--at-coral")).toBe("#10aa55");
  expect(invoke).not.toHaveBeenCalled();
  fireEvent.keyDown(field(), { key: "Enter" });
  expect(field().getAttribute("aria-invalid")).toBe("false");
  await committed("#10aa55");
});

test("the preview wears the pending colour and an ink that reads on it", () => {
  render(<ColorPicker value="#ff0000" selected={false} />);
  fireEvent.change(field(), { target: { value: "#ffe680" } });
  expect(preview().style.getPropertyValue("--at-coral")).toBe("#ffe680");
  expect(preview().style.getPropertyValue("--at-coral-ink")).toBe("#1b1712");
  fireEvent.change(field(), { target: { value: "#102060" } });
  expect(preview().style.getPropertyValue("--at-coral-ink")).toBe("#ffffff");
  // A switch on, a selected row, a slider and a today cell.
  for (const part of ["switch", "row", "slider", "today"]) expect(preview().querySelector(`[data-part="${part}"]`)).not.toBeNull();
  expect(preview().getAttribute("aria-hidden")).toBe("true");
});

test("committing the free colour already chosen sends nothing", () => {
  render(<ColorPicker value="#ff0000" selected={true} />);
  fireEvent.keyDown(area(), { key: "Enter" });
  fireEvent.keyDown(field(), { key: "Enter" });
  expect(invoke).not.toHaveBeenCalled();
});

test("the stored colour, when it changes elsewhere, shows in the picker", () => {
  const { rerender } = render(<ColorPicker value="#ff0000" selected={false} />);
  rerender(<ColorPicker value="#2040c0" selected={false} />);
  expect(field().value).toBe("#2040c0");
  expect(preview().style.getPropertyValue("--at-coral")).toBe("");
});
