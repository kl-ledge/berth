// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalSetting, ExternalWidget } from "../../../../lib/snapshot";
import { callsTo, invoke, snapshot } from "../../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

const handlers = new Map<string, Set<(event: { payload: unknown }) => void>>();
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, handler: (event: { payload: unknown }) => void) => {
    const all = handlers.get(name) ?? new Set();
    handlers.set(name, all.add(handler));
    return Promise.resolve(() => all.delete(handler));
  },
}));

import { ExternalSettings, LiveContext } from "../ExternalSettings";

const KEY: ExternalSetting = { id: "key", label: "Clé Tankerkönig", menu: false, type: "secret", optional: true, help: "Pour les prix." };
const ACCOUNT: ExternalSetting = { id: "account", label: "Compte Renault", menu: false, type: "account", fields: ["email", "password"] };
const widget = (setting: ExternalSetting, value: boolean): ExternalWidget => ({
  ...(snapshot.external[0] as ExternalWidget),
  allowed: true,
  settings: [setting],
  hidden: [],
  values: { [setting.id]: value },
});
const page = (setting: ExternalSetting, value: boolean, account?: string) => (
  <LiveContext value={{ options: {}, info: {}, accounts: account === undefined ? {} : { account } }}>
    <ExternalSettings widget={widget(setting, value)} />
  </LiveContext>
);
const field = (name: string) => screen.getByLabelText<HTMLInputElement>(name);
const type = (name: string, value: string) => fireEvent.change(field(name), { target: { value } });
const button = (name: string) => screen.getByRole("button", { name });
const click = (name: string) => act(async () => void fireEvent.click(button(name)));
/** Every word written to the console, whatever the level. */
const written: unknown[][] = [];

beforeEach(() => {
  written.length = 0;
  for (const level of ["log", "info", "warn", "error", "debug"] as const)
    vi.spyOn(console, level).mockImplementation((...words: unknown[]) => void written.push(words));
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(null));
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  expect(written).toEqual([]);
});

test("a key is typed masked, sent once, and leaves the field at once", async () => {
  const { rerender } = render(page(KEY, false));
  expect(document.body.textContent).toContain("· facultative");
  expect(screen.queryByRole("button", { name: "Retirer" })).toBeNull();
  expect([field("Clé Tankerkönig").type, field("Clé Tankerkönig").autocomplete]).toEqual(["password", "off"]);
  type("Clé Tankerkönig", "s3cret");
  fireEvent.click(button("Enregistrer"));
  expect(field("Clé Tankerkönig").value).toBe("");
  await act(async () => undefined);
  expect(callsTo("external_secret_set")).toEqual([{ widget: "countdown", key: "key", value: "s3cret" }]);
  rerender(page(KEY, true));
  expect(screen.getByText("Clé enregistrée")).toBeTruthy();
  expect(document.body.innerHTML).not.toContain("s3cret");
  button("Retirer").focus();
  await click("Retirer");
  expect(callsTo("external_secret_clear")).toEqual([{ widget: "countdown", key: "key" }]);
  rerender(page(KEY, false));
  expect(document.activeElement).toBe(field("Clé Tankerkönig"));
});

test("a key refused says why, and is not kept in the field", async () => {
  render(page({ ...KEY, optional: false }, false));
  expect(document.body.textContent).not.toContain("facultative");
  invoke.mockImplementation(() => Promise.reject("Cette clé est vide ou trop longue."));
  type("Clé Tankerkönig", "s3cret");
  await click("Enregistrer");
  expect(screen.getByRole("alert").textContent).toBe("Cette clé est vide ou trop longue.");
  expect(field("Clé Tankerkönig").value).toBe("");
});

test("nothing typed is not sent", async () => {
  render(page(KEY, false));
  await click("Enregistrer");
  expect(invoke).not.toHaveBeenCalled();
  expect(document.activeElement).toBe(field("Clé Tankerkönig"));
  cleanup();
  render(page(ACCOUNT, false));
  type("E-mail", "a@exemple.be");
  await click("Se connecter");
  expect(invoke).not.toHaveBeenCalled();
  expect(screen.getByRole("alert").textContent).toBe("Remplissez tous les champs.");
  expect(document.activeElement).toBe(field("Mot de passe"));
  expect(field("E-mail").value).toBe("a@exemple.be");
});

test("an account asks its fields in their order, waits, then shows its name", async () => {
  const { rerender } = render(page(ACCOUNT, false));
  const inputs = [...document.querySelectorAll("input")];
  expect(inputs.map((input) => [input.labels?.[0]?.textContent, input.type, input.autocomplete])).toEqual([
    ["E-mail", "email", "off"],
    ["Mot de passe", "password", "off"],
  ]);
  let answer: (value: null) => void = () => undefined;
  invoke.mockImplementation(() => new Promise((resolve) => (answer = resolve)));
  type("E-mail", "a@exemple.be");
  type("Mot de passe", "s3cret");
  button("Se connecter").focus();
  fireEvent.click(button("Se connecter"));
  expect(inputs.map(({ value }) => value)).toEqual(["", ""]);
  expect(button("Connexion…").getAttribute("aria-disabled")).toBe("true");
  expect(screen.getByRole("status").textContent).toBe("Connexion en cours, une minute au plus.");
  type("E-mail", "b@exemple.be");
  type("Mot de passe", "autre");
  fireEvent.click(button("Connexion…"));
  expect(callsTo("external_sign_in")).toEqual([{ widget: "countdown", key: "account", fields: { email: "a@exemple.be", password: "s3cret" } }]);
  await act(async () => answer(null));
  rerender(page(ACCOUNT, true, "Camille"));
  expect(screen.getByText("Camille").tagName).toBe("BDI");
  expect(screen.getByText("Camille").parentElement?.textContent).toBe("Connecté : Camille");
  expect(document.activeElement).toBe(button("Se déconnecter"));
  invoke.mockImplementation(() => Promise.resolve(null));
  await click("Se déconnecter");
  expect(callsTo("external_sign_out")).toEqual([{ widget: "countdown", key: "account" }]);
  rerender(page(ACCOUNT, false));
  expect(document.activeElement).toBe(field("E-mail"));
});

test("what the program refuses is shown as text, and nothing typed stays", async () => {
  render(page(ACCOUNT, false));
  invoke.mockImplementation(() => Promise.reject("<b>Mot de passe refusé.</b>"));
  type("E-mail", "a@exemple.be");
  type("Mot de passe", "s3cret");
  await click("Se connecter");
  expect(screen.getByRole("alert").textContent).toBe("<b>Mot de passe refusé.</b>");
  expect([field("E-mail").value, field("Mot de passe").value]).toEqual(["", ""]);
  expect(button("Se connecter").getAttribute("aria-disabled")).toBe("false");
});

test("the settings that wait for the account come once it is signed in", () => {
  const car: ExternalSetting = { id: "vin", label: "Voiture", menu: false, type: "text", default: "", when: { account: true } };
  const both = (signed: boolean) => {
    const one = widget(ACCOUNT, signed);
    return <ExternalSettings widget={{ ...one, settings: [ACCOUNT, car], hidden: signed ? [] : ["vin"], values: { ...one.values, vin: "" } }} />;
  };
  const { rerender } = render(both(false));
  expect(screen.queryByLabelText("Voiture")).toBeNull();
  rerender(both(true));
  expect(field("Voiture")).toBeTruthy();
  expect(screen.getByText("Connecté")).toBeTruthy();
});

test("a key goes whole, without the blanks around it; Rust refuses one too long", async () => {
  render(page(KEY, false));
  type("Clé Tankerkönig", ` ${"k".repeat(600)}\t`);
  expect(field("Clé Tankerkönig").maxLength).toBe(-1);
  await click("Enregistrer");
  expect(callsTo("external_secret_set")).toEqual([{ widget: "countdown", key: "key", value: "k".repeat(600) }]);
});

test("a password goes as it is typed, and one too long is said, not cut", async () => {
  render(page(ACCOUNT, false));
  type("E-mail", "a@exemple.be");
  type("Mot de passe", "x".repeat(501));
  await click("Se connecter");
  expect(invoke).not.toHaveBeenCalled();
  expect(screen.getByRole("alert").textContent).toBe("Mot de passe : 500 caractères au plus.");
  expect(document.activeElement).toBe(field("Mot de passe"));
  type("Mot de passe", " s3cret ");
  await click("Se connecter");
  expect(callsTo("external_sign_in")[0]).toMatchObject({ fields: { password: " s3cret " } });
});

test("a key that takes the place of another says so", async () => {
  render(page(KEY, true));
  expect(screen.getByRole("status").textContent).toBe("Clé enregistrée");
  type("Clé Tankerkönig", "autre");
  await click("Enregistrer");
  expect(screen.getByRole("status").textContent).toBe("Nouvelle clé enregistrée");
});

test("without the agreement nothing can be typed, and what is kept can still go", async () => {
  const waiting = (setting: ExternalSetting, value: boolean) => render(<ExternalSettings widget={{ ...widget(setting, value), allowed: false }} />);
  for (const [setting, kept, undo, command] of [
    [KEY, "Clé enregistrée", "Retirer", "external_secret_clear"],
    [ACCOUNT, "Connecté", "Se déconnecter", "external_sign_out"],
  ] as const) {
    waiting(setting, false);
    expect(document.querySelector("input")).toBeNull();
    expect(screen.getByText("Autorisez d’abord ce widget.")).toBeTruthy();
    expect(screen.queryByRole("button")).toBeNull();
    cleanup();
    waiting(setting, true);
    expect(document.querySelector("input")).toBeNull();
    expect(document.body.textContent).toContain(kept);
    await click(undo);
    expect(callsTo(command)).toHaveLength(1);
    cleanup();
  }
});

test("an account that ends by itself does not take the focus", () => {
  const { rerender } = render(page(ACCOUNT, true, "Camille"));
  rerender(page(ACCOUNT, false));
  expect(document.activeElement).toBe(document.body);
});

test("what is typed for a widget does not stay for the next one", () => {
  const of = (id: string) => <ExternalSettings widget={{ ...widget(KEY, false), id }} />;
  const { rerender } = render(of("ma-borne"));
  type("Clé Tankerkönig", "s3cret");
  rerender(of("autre"));
  expect(field("Clé Tankerkönig").value).toBe("");
});

/** Rust tells the window what became of it. */
const told = (name: string, payload: unknown) => act(() => handlers.get(name)?.forEach((handler) => handler({ payload })));

test("closing the window empties what was typed and its error; minimizing it keeps both", async () => {
  for (const [setting, name, send] of [
    [KEY, "Clé Tankerkönig", "Enregistrer"],
    [ACCOUNT, "E-mail", "Se connecter"],
  ] as const) {
    render(page(setting, false));
    invoke.mockImplementation(() => Promise.reject("Refusé."));
    type(name, "a@exemple.be");
    if (setting === KEY) {
      await click(send);
      type(name, "a@exemple.be");
    } else await click(send);
    told("berth://settings-shown", false);
    expect(field(name).value).toBe("a@exemple.be");
    expect(screen.getByRole("alert")).toBeTruthy();
    told("berth://settings-closed", null);
    expect(field(name).value).toBe("");
    expect(screen.queryByRole("alert")).toBeNull();
    cleanup();
  }
});

test("a sign-in under way when the window closes is forgotten, its answer too", async () => {
  render(page(ACCOUNT, false));
  let refuse: (line: string) => void = () => undefined;
  invoke.mockImplementation(() => new Promise((_, reject) => (refuse = reject)));
  type("E-mail", "a@exemple.be");
  type("Mot de passe", "s3cret");
  await click("Se connecter");
  told("berth://settings-closed", null);
  expect(button("Se connecter").getAttribute("aria-disabled")).toBe("false");
  await act(async () => refuse("Ce widget a changé. Rouvrez sa page et réessayez."));
  expect(screen.queryByRole("alert")).toBeNull();
});

test("a key replaced, then gone by itself, leaves the focus where it is", async () => {
  const { rerender } = render(page(KEY, true));
  type("Clé Tankerkönig", "s3cret");
  await click("Enregistrer");
  expect(screen.getByText("Nouvelle clé enregistrée")).toBeTruthy();
  field("Clé Tankerkönig").blur();
  rerender(page(KEY, false));
  expect(document.activeElement).toBe(document.body);
});

test("without the agreement, what is removed leaves the focus on its row", async () => {
  for (const [setting, action, label] of [
    [KEY, "Retirer", "Clé Tankerkönig"],
    [ACCOUNT, "Se déconnecter", "Compte Renault"],
  ] as const) {
    const held = (value: boolean) => <ExternalSettings widget={{ ...widget(setting, value), allowed: false }} />;
    const { rerender } = render(held(true));
    button(action).focus();
    await click(action);
    rerender(held(false));
    expect(document.activeElement).toBe(screen.getByRole("group", { name: label }));
    cleanup();
  }
});
