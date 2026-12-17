// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { AircraftSettingsView } from "../../../lib/snapshot";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Aircraft } from "./Aircraft";

const PARIS = { name: "Paris", region: "Île-de-France", latitude: 48.86, longitude: 2.35 };
const base: AircraftSettingsView = { followWeather: true, position: null, radiusKm: 10, hasKey: false };
const show = (aircraft: Partial<AircraftSettingsView> = {}, target = false) =>
  render(<Aircraft settings={settingsWith({ place: PARIS, aircraft: { ...base, ...aircraft } })} target={target} />);

beforeEach(() => invoke.mockResolvedValue(undefined));
afterEach(() => {
  cleanup();
  invoke.mockReset();
});

test("following the weather names the city and hides the house field", () => {
  show();
  expect(screen.getByText("Paris : le centre de la ville, pas la maison.")).toBeTruthy();
  expect(screen.queryByRole("textbox", { name: "Coordonnées de la maison" })).toBeNull();
  fireEvent.click(screen.getByRole("switch", { name: "Même lieu que la météo" }));
  expect(callsTo("set_aircraft")).toEqual([{ followWeather: false, position: null, radiusKm: 10 }]);
});

test("pasted coordinates are saved on Entrée, the radius kept", () => {
  show({ followWeather: false, radiusKm: 15 });
  const field = screen.getByRole("textbox", { name: "Coordonnées de la maison" });
  fireEvent.change(field, { target: { value: "48.85661, 2.35222" } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(callsTo("set_aircraft")).toEqual([{ followWeather: false, position: { latitude: 48.85661, longitude: 2.35222 }, radiusKm: 15 }]);
});

test("unreadable coordinates are not sent and say so", () => {
  show({ followWeather: false });
  const field = screen.getByRole("textbox", { name: "Coordonnées de la maison" });
  fireEvent.change(field, { target: { value: "chez moi" } });
  fireEvent.blur(field);
  expect(callsTo("set_aircraft")).toEqual([]);
  expect(screen.getByText("Coordonnées non reconnues : par exemple 48.8566, 2.3522.")).toBeTruthy();
  expect(field.getAttribute("aria-invalid")).toBe("true");
});

test("a saved position shows in the field", () => {
  show({ followWeather: false, position: { latitude: 48.8, longitude: 2.4 } });
  expect((screen.getByRole("textbox", { name: "Coordonnées de la maison" }) as HTMLInputElement).value).toBe("48.8, 2.4");
});

test("the key is sent once typed, never shown, and Retirer clears it", () => {
  const { rerender } = show();
  const field = screen.getByLabelText(/Clé adsb.lol/);
  expect(field.getAttribute("type")).toBe("password");
  fireEvent.change(field, { target: { value: " abc " } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(callsTo("set_aircraft_key")).toEqual([{ key: "abc" }]);
  rerender(<Aircraft settings={settingsWith({ place: PARIS, aircraft: { ...base, hasKey: true } })} />);
  expect(screen.getByPlaceholderText("Clé enregistrée")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Retirer" }));
  expect(callsTo("set_aircraft_key")).toEqual([{ key: "abc" }, { key: null }]);
});

test("it is a titled section of the Widgets page, its settings in one card, lit only when targeted", () => {
  const { container } = show({ followWeather: false }, true);
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Avions");
  expect(container.querySelector('[data-section="aircraft"]')).not.toBeNull();
  expect(container.querySelector(".berth-crumb")).toBeNull();
  const targets = container.querySelectorAll("[data-target]");
  expect(targets).toHaveLength(1);
  const groups = container.querySelectorAll(".berth-group");
  expect(groups).toHaveLength(1);
  const card = groups[0] as HTMLElement;
  expect(card).toBe(targets[0]);
  expect(card.contains(screen.getByRole("switch", { name: "Même lieu que la météo" }))).toBe(true);
  expect(card.contains(screen.getByRole("textbox", { name: "Coordonnées de la maison" }))).toBe(true);
  expect(card.contains(screen.getByRole("slider", { name: "Rayon" }))).toBe(true);
  expect(card.contains(screen.getByLabelText(/Clé adsb\.lol/))).toBe(true);
  expect(card.nextElementSibling?.className).toBe("berth-caption");
});
