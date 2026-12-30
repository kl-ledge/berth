// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalWidget } from "../../../lib/snapshot";
import { callsTo, invoke, snapshot } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { ExternalSettings } from "./ExternalSettings";

const countdown = snapshot.external[0] as ExternalWidget;
const withValues = (values: Record<string, unknown>): ExternalWidget => ({ ...countdown, values: { ...countdown.values, ...values } });
const draw = (widget = countdown) => render(<ExternalSettings widgets={[widget]} />);
const field = (label: string) => screen.getByLabelText(label) as HTMLInputElement;
const type = (label: string, value: string) => fireEvent.change(field(label), { target: { value } });
const wait = (ms: number) => act(async () => void (await vi.advanceTimersByTimeAsync(ms)));
const sent = (key: string, value: unknown) => ({ widget: "countdown", key, value });

beforeEach(() => {
  vi.useFakeTimers();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

test("a section per widget with settings, none for the others", () => {
  const { container } = render(<ExternalSettings widgets={snapshot.external} />);
  expect([...container.querySelectorAll("[data-section]")].map((el) => el.getAttribute("data-section"))).toEqual(["external:countdown"]);
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Compte à rebours");
  expect(screen.getByText("Les jours qui restent avant une date.")).toBeTruthy();
  expect(screen.getByText("Ces réglages viennent du widget. Ils valent pour toutes ses tuiles.")).toBeTruthy();
});

test("each type draws its control with the value", () => {
  draw();
  expect([field("Titre").type, field("Titre").value]).toEqual(["text", "Vacances"]);
  expect([field("Date").type, field("Date").value]).toEqual(["date", "2027-02-13"]);
  expect([field("Alerte").type, field("Alerte").value, field("Alerte").min]).toEqual(["number", "7", "0"]);
  expect(screen.getByRole("switch", { name: "Week-ends" }).getAttribute("aria-checked")).toBe("true");
  const unit = screen.getByRole("combobox", { name: "Unité" }) as HTMLSelectElement;
  expect([unit.value, [...unit.options].map((o) => o.textContent)]).toEqual(["days", ["Jours", "Semaines"]]);
});

test("a toggle and a choice are sent at once", () => {
  draw();
  fireEvent.click(screen.getByRole("switch", { name: "Week-ends" }));
  fireEvent.change(screen.getByRole("combobox", { name: "Unité" }), { target: { value: "weeks" } });
  expect(callsTo("external_set")).toEqual([sent("weekends", false), sent("unit", "weeks")]);
});

test("text, number and date are sent 400 ms after the last key", async () => {
  draw();
  type("Titre", "Sk");
  await wait(399);
  type("Titre", "Ski");
  await wait(399);
  expect(callsTo("external_set")).toEqual([]);
  await wait(1);
  expect(callsTo("external_set")).toEqual([sent("title", "Ski")]);
  type("Alerte", "3");
  type("Date", "2027-03-01");
  await wait(400);
  expect(callsTo("external_set").slice(1)).toEqual([sent("warn", 3), sent("day", "2027-03-01")]);
});

test("leaving a field, or the page, sends what waits", async () => {
  const { unmount } = draw();
  type("Titre", "Ski");
  fireEvent.blur(field("Titre"));
  expect(callsTo("external_set")).toEqual([sent("title", "Ski")]);
  type("Alerte", "2");
  unmount();
  expect(callsTo("external_set")).toEqual([sent("title", "Ski"), sent("warn", 2)]);
});

test("an emptied number is not sent and comes back when the field is left", async () => {
  draw();
  fireEvent.focus(field("Alerte"));
  type("Alerte", "");
  await wait(400);
  expect(field("Alerte").value).toBe("");
  await act(async () => void fireEvent.blur(field("Alerte")));
  expect(field("Alerte").value).toBe("7");
  expect(callsTo("external_set")).toEqual([]);
});

test("a snapshot that arrives while typing does not overwrite the field", async () => {
  const { rerender } = draw();
  fireEvent.focus(field("Titre"));
  type("Titre", "Ski");
  rerender(<ExternalSettings widgets={[withValues({ title: "Autre" })]} />);
  expect(field("Titre").value).toBe("Ski");
  await wait(400);
  type("Titre", "Ski à Noël");
  rerender(<ExternalSettings widgets={[withValues({ title: "Ski" })]} />);
  expect(field("Titre").value).toBe("Ski à Noël");
});

test("a field left alone follows the snapshot", async () => {
  const { rerender } = draw();
  fireEvent.focus(field("Titre"));
  type("Titre", "Ski");
  await act(async () => void fireEvent.blur(field("Titre")));
  rerender(<ExternalSettings widgets={[withValues({ title: "Ski" })]} />);
  rerender(<ExternalSettings widgets={[withValues({ title: "Autre" })]} />);
  expect(field("Titre").value).toBe("Autre");
});

test("a refused value stays while typed, then gives way to the last good one", async () => {
  const error = vi.spyOn(console, "error").mockImplementation(() => undefined);
  invoke.mockImplementation(() => Promise.reject("badValue"));
  draw();
  fireEvent.focus(field("Alerte"));
  type("Alerte", "-1");
  await wait(400);
  expect(field("Alerte").value).toBe("-1");
  await act(async () => void fireEvent.blur(field("Alerte")));
  expect(field("Alerte").value).toBe("7");
  expect(error).toHaveBeenCalled();
  error.mockRestore();
});

test("a text never holds more than the 500 characters the core takes, counted as it counts them", async () => {
  draw();
  type("Titre", "a".repeat(600));
  expect(field("Titre").value).toBe("a".repeat(500));
  // Two UTF-16 units each, one character for the core.
  type("Titre", "🎿".repeat(501));
  expect(field("Titre").value).toBe("🎿".repeat(500));
  await wait(400);
  expect(callsTo("external_set")).toEqual([sent("title", "🎿".repeat(500))]);
});
