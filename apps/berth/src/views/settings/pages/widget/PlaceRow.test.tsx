// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { callsTo, invoke } from "../../testing";
import { PlaceRow, type PlaceRowProps } from "./PlaceRow";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

const PARIS = { name: "Paris", region: "Île-de-France", latitude: 48.85341, longitude: 2.3488 };
const HOME = { name: "Lyon, Rhône", lat: 45.75, lon: 4.85 };
const setting: PlaceRowProps["setting"] = { id: "maison", label: "Maison", menu: false, type: "place", default: null };
const onChange = vi.fn();
const draw = (props: Partial<PlaceRowProps> = {}) =>
  render(<PlaceRow setting={setting} value={null} given={null} allowed onChange={onChange} {...props} />);
const choices = () => screen.getAllByRole("radio").map((one) => [one.textContent, one.getAttribute("aria-checked")]);
const choose = (name: string) => fireEvent.click(screen.getByRole("radio", { name }));
const search = async (text: string) => {
  fireEvent.change(screen.getByRole("textbox", { name: "Autre lieu" }), { target: { value: text } });
  await act(async () => void (await vi.advanceTimersByTimeAsync(300)));
};

beforeEach(() => {
  vi.useFakeTimers();
  onChange.mockClear();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve([PARIS]));
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

test("no place, the weather's, or another", () => {
  draw({ value: "weather", given: { name: "Lille", lat: 50.6, lon: 3 } });
  expect(choices()).toEqual([
    ["Aucun lieu", "false"],
    ["Comme la météo", "true"],
    ["Un autre lieu", "false"],
  ]);
  expect(screen.getByText("Lille : le centre de la ville, pas la maison.")).toBeTruthy();
  choose("Aucun lieu");
  expect(onChange.mock.calls).toEqual([[null]]);
});

test("a widget that starts with the weather's place can be left without one", () => {
  const weather = { ...setting, default: "weather" as const };
  draw({ setting: weather, value: "weather" });
  choose("Aucun lieu");
  expect(onChange.mock.calls).toEqual([[null]]);
  cleanup();
  draw({ setting: weather, value: null });
  expect(choices()[0]).toEqual(["Aucun lieu", "true"]);
});

test("« Un autre lieu » opens the search and changes nothing until a city is chosen", async () => {
  draw();
  choose("Un autre lieu");
  expect(onChange).not.toHaveBeenCalled();
  await search("Par");
  expect(callsTo("weather_search")).toEqual([{ query: "Par" }]);
  fireEvent.click(screen.getByRole("button", { name: "Paris, Île-de-France" }));
  expect(onChange.mock.calls).toEqual([[{ name: "Paris, Île-de-France", lat: 48.85341, lon: 2.3488 }]]);
});

test("the place chosen is shown, and choosing the weather's leaves it", () => {
  draw({ value: HOME });
  expect(choices().at(-1)).toEqual(["Un autre lieu", "true"]);
  expect(screen.getByText("Lyon, Rhône")).toBeTruthy();
  choose("Comme la météo");
  expect(onChange.mock.calls).toEqual([["weather"]]);
});

test.each(["48.8566, 2.3522", "48,8566 ; 2,3522", "48.8566 2.3522"])("« %s » is a place, and is not looked for", async (text) => {
  draw({ value: HOME });
  await search(text);
  expect(callsTo("weather_search")).toEqual([]);
  fireEvent.click(screen.getByRole("button", { name: "48.8566, 2.3522" }));
  expect(onChange.mock.calls).toEqual([[{ name: "48.8566, 2.3522", lat: 48.8566, lon: 2.3522 }]]);
});

test("coordinates off the globe are refused", async () => {
  draw({ value: HOME });
  await search("95, 2");
  expect(screen.getByRole("status").textContent).toBe("La latitude va de -90 à 90, la longitude de -180 à 180.");
});

test.each([
  "12 rue de la Paix",
  "Rue de la Loi 16, Bruxelles",
  "N° 5 avenue Foch",
  "1000 Bruxelles",
  "48.8566",
  "48.8566, 2.",
  "48.8566° N, 2.3522° E",
])("« %s » has a number: nothing is sent to the search", async (text) => {
  draw({ value: HOME });
  await search(text);
  expect(callsTo("weather_search")).toEqual([]);
  expect(screen.getByRole("status").textContent).toBe("Tapez seulement le nom de la ville, ou des coordonnées entières.");
});

test("the arrow keys move without choosing: a place is not lost, nor the weather's given, on the way", () => {
  draw({ value: HOME });
  const radio = (name: string) => screen.getByRole("radio", { name });
  radio("Un autre lieu").focus();
  fireEvent.keyDown(radio("Un autre lieu"), { key: "ArrowLeft" });
  expect(document.activeElement).toBe(radio("Comme la météo"));
  fireEvent.keyDown(radio("Comme la météo"), { key: "ArrowLeft" });
  expect(document.activeElement).toBe(radio("Aucun lieu"));
  expect(onChange).not.toHaveBeenCalled();
  fireEvent.click(radio("Aucun lieu"), { detail: 0 });
  expect(onChange.mock.calls).toEqual([[null]]);
});

test("while another place is looked for, it says which one the widget has", () => {
  draw({ value: "weather", given: { name: "Lille", lat: 50.6, lon: 3 } });
  choose("Un autre lieu");
  expect(screen.getByText("Pour l’instant : Lille")).toBeTruthy();
  cleanup();
  draw();
  choose("Un autre lieu");
  expect(screen.getByText("Pour l’instant : aucun lieu")).toBeTruthy();
});

test("the weather without a city says so, once the widget is allowed", () => {
  draw({ value: "weather" });
  expect(screen.getByText("Aucune ville n’est choisie pour la météo.")).toBeTruthy();
  cleanup();
  draw({ value: "weather", allowed: false });
  expect(screen.getByText("La ville choisie pour la météo, s’il y en a une.")).toBeTruthy();
});

test("what is found is said, and the field has the focus again after a choice", async () => {
  draw();
  choose("Un autre lieu");
  await search("Par");
  expect(screen.getByRole("status").textContent).toBe("1 ville trouvée");
  fireEvent.click(screen.getByRole("button", { name: "Paris, Île-de-France" }));
  expect(document.activeElement).toBe(screen.getByRole("textbox", { name: "Autre lieu" }));
  invoke.mockImplementation(() => Promise.resolve([PARIS, { ...PARIS, region: "Texas" }]));
  await search("Pari");
  expect(screen.getByRole("status").textContent).toBe("2 villes trouvées");
});
