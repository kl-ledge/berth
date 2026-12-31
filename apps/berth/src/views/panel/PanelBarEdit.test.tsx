// @vitest-environment jsdom
import { cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { withBar } from "../bar/testingLine";
import { fake, resetFake, sentBy } from "../bar/testing";
import { listeners, renderPanel, type Handler } from "./testing";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, handler: Handler) => {
    listeners.set(name, handler);
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

beforeEach(() => {
  resetFake(invoke);
  listeners.clear();
  fake.barWidgets = ["music", "system"];
});
afterEach(cleanup);

/** What the drawer sent: its lists and closes. */
const sent = () => sentBy(invoke).filter((call) => ["set_bar_widgets", "close_panel"].includes(call[0] as string));

/** The accessible names of the drawer's « Ajouter » buttons, in order. */
const addButtons = () =>
  screen
    .queryAllByRole("button")
    .map((button) => button.getAttribute("aria-label") ?? "")
    .filter((name) => name.startsWith("Ajouter"));

test("the drawer shows its title, its help and Terminé", async () => {
  await renderPanel({ kind: "barEdit" });
  const drawer = screen.getByRole("dialog", { name: "Modifier la barre" });
  expect(drawer.textContent).toContain("Glissez un widget dans la barre pour le déplacer, × pour le retirer.");
  expect(screen.getByRole("button", { name: "Terminé" })).toBeTruthy();
});

test("one card per bar widget not in the bar, Berth's in registry order, then the installed ones", async () => {
  await renderPanel({ kind: "barEdit" });
  expect(addButtons()).toEqual([
    "Ajouter Réseau",
    "Ajouter Avions",
    "Ajouter Mercedes",
    "Ajouter Ledge",
    "Ajouter Missions OpenRig",
    "Ajouter Compte à rebours",
  ]);
  expect(screen.getByRole("button", { name: "Ajouter Réseau" }).textContent).toContain("Débit montant et descendant");
});

test("a card carries its hint as a title, so a truncated one can be read", async () => {
  await renderPanel({ kind: "barEdit" });
  expect(screen.getByRole("button", { name: "Ajouter Réseau" }).querySelector(".berth-drawer-hint")?.getAttribute("title")).toBe(
    "Débit montant et descendant",
  );
});

test("+ appends the widget and keeps the drawer open", async () => {
  await renderPanel({ kind: "barEdit" });
  fireEvent.click(screen.getByRole("button", { name: "Ajouter Réseau" }));
  expect(sent()).toEqual([["set_bar_widgets", { kinds: ["music", "system", "network"] }]]);
  expect(screen.getByRole("dialog", { name: "Modifier la barre" })).toBeTruthy();
});

test("every widget in the bar: the empty line", async () => {
  fake.barWidgets = ["music", "system", "network", "aircraft", "mercedes", "ledge", "ledge-missions", "countdown"];
  await renderPanel({ kind: "barEdit" });
  expect(screen.getByText("Tous les widgets sont déjà dans la barre.")).toBeTruthy();
  expect(addButtons()).toEqual([]);
});

test("Terminé and Escape close the drawer", async () => {
  const first = await renderPanel({ kind: "barEdit" });
  fireEvent.click(screen.getByRole("button", { name: "Terminé" }));
  expect(sent()).toEqual([["close_panel", { choice: "dismiss", count: first.opening.count }]]);
  cleanup();
  invoke.mockClear();
  const second = await renderPanel({ kind: "barEdit" });
  fireEvent.keyDown(screen.getByRole("dialog", { name: "Modifier la barre" }), { key: "Escape" });
  expect(sent()).toEqual([["close_panel", { choice: "dismiss", count: second.opening.count }]]);
});

test("the drawer card is 640 px wide", async () => {
  await renderPanel({ kind: "barEdit" });
  expect(document.querySelector<HTMLElement>(".berth-drawer")?.style.width).toBe("640px");
});

test("the drawer takes the focus on opening, its first button with focusFirst", async () => {
  await renderPanel({ kind: "barEdit" });
  expect(document.activeElement).toBe(screen.getByRole("dialog", { name: "Modifier la barre" }));
  cleanup();
  await renderPanel({ kind: "barEdit" }, true);
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Terminé" }));
});

test("an installed widget with a line is offered after Berth's, with its hint, and added as the others", async () => {
  fake.external = [withBar(), withBar(undefined, {}, { id: "sans-ligne", name: "Sans ligne", bar: null })];
  await renderPanel({ kind: "barEdit" });
  expect(addButtons().at(-1)).toBe("Ajouter Compte à rebours");
  const card = screen.getByRole("button", { name: "Ajouter Compte à rebours" });
  expect(card.textContent).toContain("Les jours qui restent");
  fireEvent.click(card);
  expect(sent()).toEqual([["set_bar_widgets", { kinds: ["music", "system", "countdown"] }]]);
});
