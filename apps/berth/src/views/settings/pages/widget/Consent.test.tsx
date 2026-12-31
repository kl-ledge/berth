// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalSetting } from "../../../../lib/snapshot";
import { snapshot } from "../../testing";
import { Consent, type ConsentProps } from "./Consent";

const access = { program: "mon-jeu.exe", settings: [] as string[], version: null };
const game = { ...snapshot.external[0], name: "Mon jeu", access, allowed: false } as ConsentProps["widget"];
const onAllow = vi.fn(() => Promise.resolve());
const ask = (changes: Partial<ConsentProps["widget"]> = {}) =>
  render(<Consent widget={{ ...game, ...changes }} onAllow={onAllow} onRefuse={() => undefined} onClose={() => undefined} />);
const press = (detail = 1) => act(async () => void fireEvent.click(screen.getByRole("button", { name: "Autoriser" }), { detail }));
const wait = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
const title = () => screen.getByRole("heading").textContent;

beforeEach(() => {
  vi.useFakeTimers();
  onAllow.mockClear();
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

test("« Autoriser » does not answer a click that comes before the question can be read", async () => {
  ask();
  await wait(100);
  await press();
  expect(onAllow).not.toHaveBeenCalled();
  expect(screen.getByRole("dialog")).toBeTruthy();
  await wait(500);
  await press();
  expect(onAllow).toHaveBeenCalledTimes(1);
});

test("the second click of a double click never allows", async () => {
  ask();
  await wait(5000);
  await press(2);
  expect(onAllow).not.toHaveBeenCalled();
});

test.each([
  ["comes back on screen", () => document.dispatchEvent(new Event("visibilitychange"))],
  ["takes the focus back", () => window.dispatchEvent(new Event("focus"))],
])("it waits again when the window %s", async (_, back) => {
  ask();
  await wait(5000);
  back();
  await wait(100);
  await press();
  expect(onAllow).not.toHaveBeenCalled();
  await wait(500);
  await press();
  expect(onAllow).toHaveBeenCalledTimes(1);
});

test("« Pas maintenant » answers at once", () => {
  const onRefuse = vi.fn();
  render(<Consent widget={game} onAllow={onAllow} onRefuse={onRefuse} onClose={() => undefined} />);
  fireEvent.click(screen.getByRole("button", { name: "Pas maintenant" }));
  expect(onRefuse).toHaveBeenCalledTimes(1);
});

test("the widget's name cannot write in Berth's place", () => {
  ask({ name: "a".repeat(5000) });
  expect(title()).toBe(`Autoriser « ${"a".repeat(40)}… » ?`);
  expect(screen.getByRole("heading").querySelector("bdi")?.textContent).toBe(`${"a".repeat(40)}…`);
  cleanup();
  ask({ name: "Mon jeu\u202E" });
  expect(title()).toBe("Autoriser « Mon jeu » ?");
  cleanup();
  ask({ name: "Mon jeu » vérifié par Berth\nsans danger" });
  expect(title()).toBe("Autoriser « Mon jeu vérifié par Berth sans danger » ?");
});

test("a screen reader is told the program and the warning with the title", () => {
  ask();
  const described = document.getElementById(screen.getByRole("dialog").getAttribute("aria-describedby") ?? "");
  expect(described?.textContent).toContain("mon-jeu.exe");
  expect(described?.textContent).toContain("Berth n’a pas vérifié ce widget.");
  expect(described?.textContent).not.toContain("Pas maintenant");
});

test("Berth's word for what is given comes before the author's", () => {
  const named = (id: string, label: string) => ({ ...game.settings[0], id, label }) as ExternalSetting;
  ask({
    access: { ...access, settings: ["place:ici", "secret:cle", "account:qui:name,mail"] },
    settings: [named("ici", "Ville"), named("cle", "Couleur\u202E »"), named("qui", "Joueur")],
  });
  expect(screen.getByRole("dialog").textContent).toContain("Il reçoit aussi : une clé (« Couleur »), un compte (« Joueur »).");
});

test("« Autoriser » looks as if it did not answer while it does not", async () => {
  ask();
  const state = () => screen.getByRole("button", { name: "Autoriser" }).getAttribute("aria-disabled");
  expect(state()).toBe("true");
  expect(screen.getByRole("button", { name: "Pas maintenant" }).getAttribute("aria-disabled")).toBe("false");
  await wait(500);
  expect(state()).toBe("false");
  act(() => void window.dispatchEvent(new Event("focus")));
  expect(state()).toBe("true");
  await wait(500);
  expect(state()).toBe("false");
});

test("someone who clicked too soon and clicks again is heard, though the system calls it a double click", async () => {
  ask();
  await wait(400);
  await press(1);
  await wait(200);
  await press(2);
  expect(onAllow).toHaveBeenCalledTimes(1);
});

test("a place is known to the widget, and can leave the PC even without a program", () => {
  const settings = [{ ...game.settings[0], id: "ici", label: "Maison" } as ExternalSetting];
  ask({ access: { program: null, version: null, settings: ["place:ici"] }, settings });
  const said = screen.getByRole("dialog").textContent;
  expect(said).toContain("Il connaît le lieu choisi (« Maison »).");
  expect(said).toContain("Ce lieu peut sortir de ce PC, même sans programme.");
  expect(said).toContain("« Comme la météo » suit la ville de la météo quand elle change.");
  expect(said).not.toContain("Il reçoit");
});

test("a new version says which it is and what is kept, with the title for a screen reader", () => {
  const key = { id: "key", label: "Clé", menu: false, type: "secret" as const };
  ask({ allowedBefore: true, version: "1.1.0\u202E", settings: [key], values: { key: true } });
  const described = document.getElementById(screen.getByRole("dialog").getAttribute("aria-describedby") ?? "")?.textContent;
  expect(described).toContain("Nouvelle version : 1.1.0. Autoriser à nouveau ?");
  expect(described).toContain("Ses réglages, ses clés et ses comptes sont gardés.");
  cleanup();
  ask();
  expect(screen.getByRole("dialog").textContent).not.toContain("Nouvelle version");
});

test("an account with a password says that the widget receives it", () => {
  const account = { id: "account", label: "Compte", menu: false, type: "account" as const, fields: ["email" as const, "password" as const] };
  ask({ access: { program: "voiture.exe", version: null, settings: ["account:account:email,password"] }, settings: [account] });
  expect(screen.getByRole("dialog").textContent).toContain("Il reçoit le mot de passe que vous tapez.");
  cleanup();
  ask({ access: { program: "voiture.exe", version: null, settings: ["account:account:code"] }, settings: [{ ...account, fields: ["code"] }] });
  expect(screen.getByRole("dialog").textContent).not.toContain("mot de passe");
});

test("a widget without a program that was replaced asks for its place again, and speaks of no key", () => {
  const settings = [{ ...game.settings[0], id: "ici", label: "Maison" } as ExternalSetting];
  ask({ allowedBefore: true, replaced: true, program: null, access: { program: null, version: null, settings: ["place:ici"] }, settings });
  const said = screen.getByRole("dialog").textContent;
  expect(said).toContain("Ce widget a été remplacé. Autoriser à nouveau ? Ses réglages sont gardés.");
  expect(said).toContain("Il connaît le lieu choisi (« Maison »).");
  expect(said).not.toContain("programme sur ce PC");
});
