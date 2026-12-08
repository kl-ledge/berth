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

const LYON = { name: "Lyon", region: "Auvergne-Rhône-Alpes", latitude: 45.76, longitude: 4.84 };
const base: AircraftSettingsView = { followWeather: true, position: null, radiusKm: 10, hasKey: false };
const show = (aircraft: Partial<AircraftSettingsView> = {}) =>
  render(<Aircraft settings={settingsWith({ place: LYON, aircraft: { ...base, ...aircraft } })} />);

beforeEach(() => invoke.mockResolvedValue(undefined));
afterEach(() => {
  cleanup();
  invoke.mockReset();
});

test("following the weather names the city and hides the house field", () => {
  show();
  expect(screen.getByText("Lyon : le centre de la ville, pas la maison.")).toBeTruthy();
  expect(screen.queryByRole("textbox", { name: "Coordonnées de la maison" })).toBeNull();
  fireEvent.click(screen.getByRole("switch", { name: "Même lieu que la météo" }));
  expect(callsTo("set_aircraft")).toEqual([{ followWeather: false, position: null, radiusKm: 10 }]);
});

test("pasted coordinates are saved on Entrée, the radius kept", () => {
  show({ followWeather: false, radiusKm: 15 });
  const field = screen.getByRole("textbox", { name: "Coordonnées de la maison" });
  fireEvent.change(field, { target: { value: "45.76401, 4.83566" } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(callsTo("set_aircraft")).toEqual([
    { followWeather: false, position: { latitude: 45.76401, longitude: 4.83566 }, radiusKm: 15 },
  ]);
});

test("unreadable coordinates are not sent and say so", () => {
  show({ followWeather: false });
  const field = screen.getByRole("textbox", { name: "Coordonnées de la maison" });
  fireEvent.change(field, { target: { value: "chez moi" } });
  fireEvent.blur(field);
  expect(callsTo("set_aircraft")).toEqual([]);
  expect(screen.getByText("Coordonnées non reconnues : par exemple 45.7640, 4.8357.")).toBeTruthy();
  expect(field.getAttribute("aria-invalid")).toBe("true");
});

test("a saved position shows in the field", () => {
  show({ followWeather: false, position: { latitude: 45.7, longitude: 4.9 } });
  expect((screen.getByRole("textbox", { name: "Coordonnées de la maison" }) as HTMLInputElement).value).toBe("45.7, 4.9");
});

test("the key is sent once typed, never shown, and Retirer clears it", () => {
  const { rerender } = show();
  const field = screen.getByLabelText(/Clé adsb.lol/);
  expect(field.getAttribute("type")).toBe("password");
  fireEvent.change(field, { target: { value: " abc " } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(callsTo("set_aircraft_key")).toEqual([{ key: "abc" }]);
  rerender(<Aircraft settings={settingsWith({ place: LYON, aircraft: { ...base, hasKey: true } })} />);
  expect(screen.getByPlaceholderText("Clé enregistrée")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Retirer" }));
  expect(callsTo("set_aircraft_key")).toEqual([{ key: "abc" }, { key: null }]);
});
