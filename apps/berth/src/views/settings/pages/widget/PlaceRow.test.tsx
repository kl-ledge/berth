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
const draw = (props: Partial<PlaceRowProps> = {}) => render(<PlaceRow setting={setting} value={null} given={null} onChange={onChange} {...props} />);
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

test("no place, the weather's, or another; without a place by default, none can be chosen again", () => {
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

test("a widget that starts with the weather's place has no « Aucun lieu »", () => {
  draw({ setting: { ...setting, default: "weather" }, value: "weather" });
  expect(choices()).toEqual([
    ["Comme la météo", "true"],
    ["Un autre lieu", "false"],
  ]);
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

test("an address is not sent to the search", async () => {
  draw({ value: HOME });
  await search("12 rue de la Paix");
  expect(callsTo("weather_search")).toEqual([]);
  expect(screen.getByRole("status").textContent).toBe("Une adresse n’est pas acceptée : cherchez la ville.");
});
