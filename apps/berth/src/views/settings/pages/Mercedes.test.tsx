// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { MercedesSettingsView } from "../../../lib/snapshot";
import { callsTo, invoke, settingsWith } from "../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

import { Mercedes } from "./Mercedes";

const EQA = { fin: "W1K0000000000001", name: "EQA 250+" };
const signedOut: MercedesSettingsView = { email: null, cars: [], car: null, session: "none" };
const active: MercedesSettingsView = { email: "prenom@exemple.be", cars: [EQA], car: EQA.fin, session: "active" };
const show = (mercedes: Partial<MercedesSettingsView> = {}, widget: unknown = undefined, target = false) =>
  render(<Mercedes settings={settingsWith({ mercedes: { ...signedOut, ...mercedes } })} widget={widget} target={target} />);

const email = () => screen.getByLabelText("E-mail") as HTMLInputElement;
const password = () => screen.getByLabelText("Mot de passe") as HTMLInputElement;
const fill = () => {
  fireEvent.change(email(), { target: { value: "prenom@exemple.be" } });
  fireEvent.change(password(), { target: { value: "secret" } });
};

beforeEach(() => invoke.mockResolvedValue(undefined));
afterEach(() => {
  cleanup();
  invoke.mockReset();
});

test("shows_form_when_signed_out", () => {
  const { container } = show();
  expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Mercedes");
  expect(container.querySelector('[data-section="mercedes"]')).not.toBeNull();
  expect(screen.getByText("Compte Mercedes me")).toBeTruthy();
  expect(email().getAttribute("type")).toBe("email");
  expect(password().getAttribute("type")).toBe("password");
  expect(screen.getByRole("button", { name: "Se connecter" })).toBeTruthy();
  expect(screen.getByText(/Le mot de passe n.est pas gardé/)).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Se déconnecter" })).toBeNull();
});

test("submit_calls_sign_in_and_clears_password", async () => {
  show();
  fill();
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: "Se connecter" })));
  expect(callsTo("mercedes_sign_in")).toEqual([{ email: "prenom@exemple.be", password: "secret" }]);
  expect(password().value).toBe("");
});

test("connecting disables the button and says so", async () => {
  let settle: () => void = () => {};
  invoke.mockReturnValue(new Promise<void>((resolve) => (settle = resolve)));
  show();
  fill();
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: "Se connecter" })));
  const busy = screen.getByRole("button", { name: "Connexion…" }) as HTMLButtonElement;
  expect(busy.disabled).toBe(true);
  await act(async () => settle());
  expect(screen.getByRole("button", { name: "Se connecter" })).toBeTruthy();
});

test("shows_error_message", async () => {
  invoke.mockRejectedValue("E-mail ou mot de passe refusé.");
  show();
  fill();
  await act(async () => void fireEvent.click(screen.getByRole("button", { name: "Se connecter" })));
  expect(screen.getByText("E-mail ou mot de passe refusé.")).toBeTruthy();
  expect(password().value).toBe("");
  expect(email().value).toBe("prenom@exemple.be");
});

test("shows_refused_warning", () => {
  show({ session: "refused", email: "prenom@exemple.be" });
  expect(screen.getByText("Mercedes a refusé la connexion enregistrée. Reconnecte-toi.")).toBeTruthy();
  expect(email().value).toBe("prenom@exemple.be");
});

test("shows_account_when_active", () => {
  const { container } = show(active, { state: "ready", car: "EQA 250+", measuredAt: Date.now() - 2 * 60_000 });
  expect(screen.getByText("prenom@exemple.be · EQA 250+")).toBeTruthy();
  expect(screen.getByText("Toutes les 5 minutes, tant qu'une tuile est affichée. Pause de 0 h à 6 h 05.")).toBeTruthy();
  expect(screen.getByText("il y a 2 min")).toBeTruthy();
  expect(screen.queryByLabelText("Mot de passe")).toBeNull();
  expect(container.querySelectorAll(".berth-group")).toHaveLength(1);
  fireEvent.click(screen.getByRole("button", { name: "Se déconnecter" }));
  expect(callsTo("mercedes_sign_out")).toEqual([undefined]);
});

test("the reading row gives the age of the car's last update", () => {
  show(active, { state: "ready", car: "EQA 250+", measuredAt: Date.now() - 16 * 3_600_000, updatedAt: Date.now() - 4 * 60_000 });
  expect(screen.getByText("il y a 4 min")).toBeTruthy();
});

test("the reading row waits for the first reading, or says Mercedes does not answer", () => {
  show(active, { state: "waiting", car: "EQA 250+" });
  expect(screen.getByText("En attente du premier relevé")).toBeTruthy();
  cleanup();
  show(active, { state: "waiting", car: "EQA 250+", unreachable: true });
  expect(screen.getByText("Mercedes ne répond pas")).toBeTruthy();
});

test("shows_sign_out_error_once_signed_out", async () => {
  invoke.mockRejectedValueOnce("La clé de connexion n'a pas pu être effacée.");
  const { rerender } = show(active);
  await act(async () => {
    fireEvent.click(screen.getByRole("button", { name: "Se déconnecter" }));
  });
  rerender(<Mercedes settings={settingsWith({ mercedes: signedOut })} widget={undefined} />);
  expect(screen.getByRole("alert").textContent).toBe("La clé de connexion n'a pas pu être effacée.");
});

test("car_row_only_with_two_cars", () => {
  const { rerender } = show(active);
  expect(screen.queryByRole("group", { name: "Voiture" })).toBeNull();
  const two = { ...active, cars: [EQA, { fin: "W1K0000000000002", name: "EQB 300" }] };
  rerender(<Mercedes settings={settingsWith({ mercedes: two })} widget={undefined} />);
  expect(screen.getByRole("group", { name: "Voiture" })).toBeTruthy();
  expect(screen.getByRole("button", { name: "EQA 250+" }).getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(screen.getByRole("button", { name: "EQB 300" }));
  expect(callsTo("set_mercedes_car")).toEqual([{ fin: "W1K0000000000002" }]);
});
