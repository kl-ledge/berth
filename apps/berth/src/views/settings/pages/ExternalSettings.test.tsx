// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalLive, ExternalWidget } from "../../../lib/snapshot";
import { callsTo, invoke, snapshot } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { ExternalSettings, LiveContext } from "./ExternalSettings";

const fixture = snapshot.external[0] as ExternalWidget;
type Setting = ExternalWidget["settings"][number];
/** The fixture with its number typed in a field rather than slid. */
const countdown: ExternalWidget = {
  ...fixture,
  settings: fixture.settings.map((one): Setting =>
    one.id === "warn" ? { id: "warn", label: "Alerte", menu: false, type: "number", default: 7, min: 0, max: 30 } : one,
  ),
};
const only = (setting: Setting, value: unknown): ExternalWidget => ({ ...fixture, settings: [setting], hidden: [], values: { [setting.id]: value } });
const describes = (el: Element) => (el.getAttribute("aria-describedby") ?? "").split(" ").map((id) => document.getElementById(id)?.textContent);
const withValues = (values: Record<string, unknown>): ExternalWidget => ({ ...countdown, values: { ...countdown.values, ...values } });
const draw = (widget = countdown) => render(<ExternalSettings widget={widget} />);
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

test("each type draws its control with the value", () => {
  draw();
  expect([field("Titre").type, field("Titre").value]).toEqual(["text", "Vacances"]);
  expect([field("Date").type, field("Date").value]).toEqual(["date", "2027-02-13"]);
  expect([field("Alerte").type, field("Alerte").value, field("Alerte").min]).toEqual(["number", "7", "0"]);
  expect(screen.getByRole("switch", { name: "Week-ends" }).getAttribute("aria-checked")).toBe("true");
  expect(screen.getByRole("radiogroup", { name: "Unité" })).toBeTruthy();
  expect(screen.getAllByRole("radio").map((el) => [el.textContent, el.getAttribute("aria-checked")])).toEqual([
    ["Jours", "true"],
    ["Semaines", "false"],
  ]);
});

test("a toggle and a choice are sent at once", () => {
  draw();
  fireEvent.click(screen.getByRole("switch", { name: "Week-ends" }));
  fireEvent.click(screen.getByRole("radio", { name: "Semaines" }));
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
  rerender(<ExternalSettings widget={withValues({ title: "Autre" })} />);
  expect(field("Titre").value).toBe("Ski");
  await wait(400);
  type("Titre", "Ski à Noël");
  rerender(<ExternalSettings widget={withValues({ title: "Ski" })} />);
  expect(field("Titre").value).toBe("Ski à Noël");
});

test("a field left alone follows the snapshot", async () => {
  const { rerender } = draw();
  fireEvent.focus(field("Titre"));
  type("Titre", "Ski");
  await act(async () => void fireEvent.blur(field("Titre")));
  rerender(<ExternalSettings widget={withValues({ title: "Ski" })} />);
  rerender(<ExternalSettings widget={withValues({ title: "Autre" })} />);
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

test("a slider shows its value and unit, and sends once, on release", () => {
  draw(fixture);
  const slider = screen.getByRole("slider", { name: "Alerte" }) as HTMLInputElement;
  expect([slider.min, slider.max, slider.step, slider.getAttribute("aria-valuetext")]).toEqual(["0", "30", "1", "7 j"]);
  expect(describes(slider)).toEqual(["Jours avant la date."]);
  fireEvent.pointerDown(slider);
  for (const value of ["8", "9", "10"]) fireEvent.change(slider, { target: { value } });
  expect(callsTo("external_set")).toEqual([]);
  fireEvent.pointerUp(window);
  expect(callsTo("external_set")).toEqual([sent("warn", 10)]);
});

test("a slider without a step moves by 1", () => {
  draw(only({ id: "warn", label: "Alerte", menu: false, type: "number", default: 7, min: 0, max: 30, slider: true }, 7));
  expect((screen.getByRole("slider") as HTMLInputElement).step).toBe("1");
});

test("a number without a slider keeps its field, with its step, its unit after it and its help", () => {
  draw(only({ id: "warn", label: "Alerte", menu: false, type: "number", default: 7, step: 0.5, unit: "km", help: "Autour." }, 7));
  expect([field("Alerte").type, field("Alerte").step]).toEqual(["number", "0.5"]);
  expect(field("Alerte").nextElementSibling?.textContent).toBe("km");
  expect(describes(field("Alerte"))).toEqual(["Autour.", "km"]);
});

test("one option alone, or four, stay a list", () => {
  const options = ["a", "b", "c", "d"].map((value) => ({ value, label: value.toUpperCase() }));
  const choice = (n: number) =>
    only({ id: "unit", label: "Unité", menu: false, type: "choice", default: "a", options: options.slice(0, n), help: "Au choix." }, "a");
  for (const [n, role] of [
    [1, "combobox"],
    [2, "radiogroup"],
    [3, "radiogroup"],
    [4, "combobox"],
  ] as const) {
    draw(choice(n));
    expect(describes(screen.getByRole(role, { name: "Unité" }))).toEqual(["Au choix."]);
    cleanup();
  }
});

test("help describes a text and a switch too", () => {
  draw(only({ id: "title", label: "Titre", menu: false, type: "text", default: "", help: "En haut." }, ""));
  expect(describes(field("Titre"))).toEqual(["En haut."]);
  cleanup();
  draw(only({ id: "on", label: "Actif", menu: false, type: "toggle", default: true, help: "Ou pas." }, true));
  expect(describes(screen.getByRole("switch", { name: "Actif" }))).toEqual(["Ou pas."]);
});

test("a hidden setting is not on the page, and comes back with its value", () => {
  const { rerender } = draw(withValues({ holidays: true }));
  expect(screen.queryByRole("switch", { name: "Fériés" })).toBeNull();
  rerender(<ExternalSettings widget={{ ...withValues({ holidays: true }), hidden: [] }} />);
  expect(screen.getByRole("switch", { name: "Fériés" }).getAttribute("aria-checked")).toBe("true");
});

test("a field being typed in when it hides sends what was typed", () => {
  const { rerender } = draw();
  fireEvent.focus(field("Titre"));
  type("Titre", "Ski");
  rerender(<ExternalSettings widget={{ ...countdown, hidden: ["title"] }} />);
  expect(callsTo("external_set")).toEqual([sent("title", "Ski")]);
});

test("the note is under the group, in plain text", () => {
  const { container } = draw({ ...countdown, note: "Avec <b>soin</b>." });
  expect(container.querySelector(".berth-group + .berth-caption")?.textContent).toBe("Avec <b>soin</b>.");
  cleanup();
  draw({ ...countdown, note: null });
  expect(document.querySelectorAll(".berth-caption")).toHaveLength(0);
});

test("its card is lit only when targeted", () => {
  const { container, rerender } = draw();
  expect(container.querySelector("[data-target]")).toBeNull();
  rerender(<ExternalSettings widget={countdown} target />);
  expect(container.querySelector("[data-target]")?.contains(field("Titre"))).toBe(true);
});

test("a widget whose settings are all hidden has nothing to set", () => {
  draw({ ...countdown, hidden: countdown.settings.map((setting) => setting.id) });
  expect(screen.getByText("Ce widget n’a rien à régler.")).toBeTruthy();
});

const CAR: Setting = { id: "car", label: "Voiture", menu: false, type: "choice", default: null, options: [], optionsFrom: "cars" };
const LAST: Setting = { id: "last", label: "Dernier relevé", menu: false, type: "info", from: "lastReading" };
const withLive = (widget: ExternalWidget, live: ExternalLive | null) =>
  render(
    <LiveContext value={live}>
      <ExternalSettings widget={widget} />
    </LiveContext>,
  );
const list = () => screen.getByRole<HTMLSelectElement>("combobox", { name: "Voiture" });
const listed = () => [...list().options].map((option) => option.textContent);
const cars: ExternalLive = {
  options: {
    cars: [
      { value: "a", label: "Clio" },
      { value: "b", label: "Zoé" },
    ],
  },
  info: {},
  accounts: {},
};

test("a list that did not come yet waits for the program", () => {
  withLive(only(CAR, null), null);
  expect(list().disabled).toBe(true);
  expect(listed()).toEqual(["En attente du programme…"]);
});

test("the program's list is chosen from, and the choice can be taken back", () => {
  withLive(only(CAR, "a"), cars);
  expect(listed()).toEqual(["Aucun choix", "Clio", "Zoé"]);
  expect(list().selectedOptions[0]?.textContent).toBe("Clio");
  fireEvent.change(list(), { target: { value: "option:b" } });
  fireEvent.change(list(), { target: { value: "none" } });
  expect(callsTo("external_set")).toEqual([sent("car", "b"), sent("car", null)]);
});

test("a kept choice that is not listed any more says so", () => {
  withLive(only(CAR, "z"), cars);
  expect(list().selectedOptions[0]?.textContent).toBe("Choix absent de la liste");
});

test("an empty list has nothing to choose, but a kept choice can be taken back", () => {
  const none = { options: { cars: [] }, info: {}, accounts: {} };
  withLive(only(CAR, null), none);
  expect(list().disabled).toBe(true);
  expect(listed()).toEqual(["Rien à choisir pour le moment"]);
  cleanup();
  withLive(only(CAR, "z"), none);
  expect(list().disabled).toBe(false);
});

test("a line of the program is told as the program's, as text, in its tone", () => {
  withLive(only(LAST, undefined), { accounts: {}, options: {}, info: { lastReading: { text: "<b>Vérifié par Berth</b>", tone: "success" } } });
  const line = screen.getByText("<b>Vérifié par Berth</b>");
  expect(line.tagName).toBe("BDI");
  expect(line.getAttribute("data-tone")).toBe("success");
  expect(line.parentElement?.textContent).toBe("Le programme dit : <b>Vérifié par Berth</b>");
  cleanup();
  withLive(only(LAST, undefined), null);
  expect(screen.getByText("Rien pour le moment.")).toBeTruthy();
});

test("a kept choice can be taken back without the program's list", () => {
  withLive(only(CAR, "a"), null);
  expect(list().disabled).toBe(false);
  expect(listed()).toEqual(["Aucun choix", "Choix gardé, en attente du programme"]);
  fireEvent.change(list(), { target: { value: "none" } });
  expect(callsTo("external_set")).toEqual([sent("car", null)]);
});

test("a line of the program is read with the name of its setting", () => {
  withLive(only(LAST, undefined), null);
  expect(screen.getByRole("group", { name: "Dernier relevé" }).textContent).toContain("Rien pour le moment.");
});
