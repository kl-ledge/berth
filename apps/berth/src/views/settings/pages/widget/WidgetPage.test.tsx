// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import type { ExternalWidget, SettingsView, Snapshot, TileView } from "../../../../lib/snapshot";
import { callsTo, invoke, settingsWith, snapshot } from "../../testing";

vi.mock("@tauri-apps/api/core", async () => {
  const { invoke } = await import("../../testing");
  return { invoke: (...args: unknown[]) => invoke(...args) };
});

/** The listeners of Rust's events, by name. */
const handlers = new Map<string, Set<(event: { payload: unknown }) => void>>();
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, handler: (event: { payload: unknown }) => void) => {
    const all = handlers.get(name) ?? new Set();
    handlers.set(name, all.add(handler));
    return Promise.resolve(() => all.delete(handler));
  },
}));

import { SETTINGS_SHOWN_EVENT } from "../../preview/useWindowShown";
import { Previews } from "../../preview/InstalledPreview";
import { WidgetPage } from "./WidgetPage";

const [countdown, broken] = snapshot.external as [ExternalWidget, ExternalWidget];
const COUNTDOWN = "external:countdown";
const tile = (id: number, kind: string, size = "1x1") => ({ ...snapshot.tiles[0], id, kind, size }) as TileView;
const state = (changes: Partial<Snapshot> = {}, settings: Partial<SettingsView> = {}): Snapshot => ({
  ...snapshot,
  ...changes,
  settings: settingsWith(settings),
});
const withWidget = (changes: Partial<ExternalWidget>) => state({ external: [{ ...countdown, ...changes }] });
const onBack = vi.fn();
const page = (kind: string, shown: Snapshot, lit = false, allow = 0) => (
  <Previews>
    <WidgetPage kind={kind} snapshot={shown} lit={lit} allow={allow} onBack={onBack} />
  </Previews>
);
const draw = (kind: string, shown = state()) => render(page(kind, shown));
const button = (name: string | RegExp) => screen.getByRole("button", { name });
const click = (name: string) => act(async () => void fireEvent.click(button(name)));
const titles = () => screen.queryAllByRole("heading", { level: 2 }).map((h) => h.textContent);
/** The card under the heading `title`. */
const part = (title: string) => screen.getByRole("region", { name: title });
const answer = (name: string, reply: () => Promise<unknown>) =>
  invoke.mockImplementation((asked: string) => (asked === name ? reply() : Promise.resolve(undefined)));

beforeEach(() => {
  // jsdom has no layout, so no scrollIntoView.
  Element.prototype.scrollIntoView = () => undefined;
  onBack.mockClear();
  invoke.mockReset();
  invoke.mockImplementation(() => Promise.resolve(undefined));
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

test("the page says which widget it is, and goes back to the list", () => {
  draw(COUNTDOWN);
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Compte à rebours");
  expect(screen.getByText("Les jours qui restent avant une date.")).toBeTruthy();
  expect(titles()).toEqual(["Affichage", "Réglages", "À propos de ce widget"]);
  fireEvent.click(button("Widgets"));
  expect(onBack).toHaveBeenCalledOnce();
});

test("one of Berth's widgets has no « À propos »", () => {
  draw("clock");
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Horloge");
  expect(titles()).toEqual(["Affichage", "Réglages"]);
  expect(screen.getByText("Ce widget n’a rien à régler.")).toBeTruthy();
});

const sizes = () => screen.getByRole("group", { name: "Taille de l’aperçu" });
const pressed = () => [...sizes().querySelectorAll('[aria-pressed="true"]')].map((el) => el.textContent);

test("the preview offers the widget's sizes, the first one chosen", () => {
  const { container } = draw(COUNTDOWN);
  expect([...sizes().children].map((el) => el.textContent)).toEqual(["1×1", "2×1", "Barre"]);
  expect(pressed()).toEqual(["1×1"]);
  expect(screen.getByText("Aperçu")).toBeTruthy();
  fireEvent.click(button("2×1"));
  expect(pressed()).toEqual(["2×1"]);
  expect((container.querySelector(".berth-tile") as HTMLElement).style.width).toBe("298px");
});

test("a widget with a range of sizes says so, and one that loses the chosen size goes back to the first", () => {
  const range = (offered: ExternalWidget["sizes"]) => withWidget({ sizes: offered, sizeRange: { min: "1x1", max: "4x4" } });
  const { rerender } = draw(COUNTDOWN, range(["1x1", "4x4"]));
  expect(screen.getByText("Aperçu · de 1×1 à 4×4")).toBeTruthy();
  fireEvent.click(button("4×4"));
  rerender(page(COUNTDOWN, range(["2x1", "2x2"])));
  expect(pressed()).toEqual(["2×1"]);
});

test("the preview is scaled down to 560 × 330, never up", () => {
  const { container } = draw(COUNTDOWN, withWidget({ sizes: ["1x1", "4x1", "4x4"] }));
  const zoom = () => Number((container.querySelector(".berth-wp-zoom") as HTMLElement).style.zoom);
  expect(zoom()).toBe(1);
  fireEvent.click(button("4×1"));
  expect(zoom()).toBeCloseTo(560 / 610);
  fireEvent.click(button("4×4"));
  expect(zoom()).toBeCloseTo(330 / 642);
});

test("the frame of an installed widget, which lies outside the page, is scaled as its tile", () => {
  const { container } = draw(COUNTDOWN, withWidget({ sizes: ["1x1", "4x4"] }));
  const scale = () => (container.querySelector("iframe") as HTMLIFrameElement).style.transform;
  expect(scale()).toBe("");
  fireEvent.click(button("4×4"));
  expect(Number(/^scale\((.+)\)$/.exec(scale())?.[1])).toBeCloseTo(330 / 642, 5);
  fireEvent.click(button("1×1"));
  expect(scale()).toBe("");
});

test("the note of a widget without any setting is shown", () => {
  draw(COUNTDOWN, withWidget({ settings: [], note: "La date reste sur ce PC." }));
  expect(part("Réglages").textContent).toBe("RéglagesCe widget n’a rien à régler.La date reste sur ce PC.");
});

test("one of Berth's widgets shows what its tile would, out of reach, and asks for nothing", () => {
  const { container } = draw("mercedes");
  const preview = screen.getByRole("group", { name: "Aperçu de Mercedes" });
  expect(preview.querySelector("[inert] .berth-tile")).not.toBeNull();
  for (const el of preview.querySelectorAll("button")) fireEvent.click(el);
  expect(invoke).not.toHaveBeenCalled();
  expect(container.querySelector("iframe")).toBeNull();
});

test("« Dans la barre du haut » is for the widgets with a bar view, last in the bar when turned on", () => {
  draw("clock", state({}, { barWidgets: ["aircraft"] }));
  const bar = screen.queryByRole("switch", { name: "Dans la barre du haut" });
  expect(bar).toBeNull();
  cleanup();
  const { rerender } = draw("music", state({}, { barWidgets: ["aircraft"] }));
  fireEvent.click(screen.getByRole("switch", { name: "Dans la barre du haut" }));
  rerender(page("music", state({}, { barWidgets: ["music", "aircraft"] })));
  fireEvent.click(screen.getByRole("switch", { name: "Dans la barre du haut" }));
  expect(callsTo("set_bar_widgets")).toEqual([{ kinds: ["aircraft", "music"] }, { kinds: ["aircraft"] }]);
  cleanup();
  draw(COUNTDOWN, state({}, { barWidgets: ["music"] }));
  fireEvent.click(screen.getByRole("switch", { name: "Dans la barre du haut" }));
  expect(callsTo("set_bar_widgets").at(-1)).toEqual({ kinds: ["music", "countdown"] });
  cleanup();
  draw(COUNTDOWN, withWidget({ bar: null }));
  expect(screen.queryByRole("switch", { name: "Dans la barre du haut" })).toBeNull();
});

test("each tile has a chip that takes it away, and the focus stays on the page", async () => {
  const { rerender } = draw(COUNTDOWN, state({ tiles: [tile(4, "countdown"), tile(5, "clock"), tile(6, "countdown", "2x1")] }));
  expect([...part("Affichage").querySelectorAll("li")].map((el) => el.textContent)).toEqual(["1×1", "2×1"]);
  await click("Retirer la tuile 2×1");
  expect(callsTo("widget_remove")).toEqual([{ id: 6 }]);
  expect(document.activeElement).toBe(button("Ajouter une tuile"));
  rerender(page(COUNTDOWN, state({ tiles: [] })));
  expect(part("Affichage").textContent).toContain("Aucune tuile");
});

test("a tile is added, and a full screen is said until it works", async () => {
  draw("clock");
  answer("widget_add", () => Promise.reject("noRoom"));
  await click("Ajouter une tuile");
  expect(callsTo("widget_add")).toEqual([{ kind: "clock" }]);
  expect(screen.getByText("Pas de place libre sur cet écran.")).toBeTruthy();
  answer("widget_add", () => Promise.resolve(7));
  await click("Ajouter une tuile");
  expect(screen.queryByText("Pas de place libre sur cet écran.")).toBeNull();
});

test("under a locked layout a tile stays, and one can still be added", async () => {
  draw(COUNTDOWN, state({ tiles: [tile(4, "countdown")] }, { locked: true }));
  expect(button("Retirer la tuile 1×1").getAttribute("aria-disabled")).toBe("true");
  await click("Retirer la tuile 1×1");
  expect(callsTo("widget_remove")).toEqual([]);
  expect(screen.getByText("La disposition est verrouillée.")).toBeTruthy();
  await click("Ajouter une tuile");
  expect(callsTo("widget_add")).toEqual([{ kind: "countdown" }]);
});

test("each of Berth's widgets with options has its form, lit only when asked for", () => {
  for (const [kind, label] of [
    ["weather", "Rechercher une ville"],
    ["aircraft", "Rayon"],
    ["mercedes", "E-mail"],
  ] as const) {
    const { container } = draw(kind);
    const found = screen.queryByLabelText(label) ?? screen.queryByPlaceholderText(label);
    expect(part("Réglages").contains(found), kind).toBe(true);
    expect(container.querySelector("[data-target]")).toBeNull();
    cleanup();
  }
  const { container } = render(page("lol", state(), true));
  expect(container.querySelector("[data-target]")?.contains(screen.getByRole("group", { name: "File classée" }))).toBe(true);
});

test("an installed widget draws the settings it declares; without any, says so", () => {
  const { rerender } = draw(COUNTDOWN);
  expect(part("Réglages").contains(screen.getByRole("textbox", { name: "Titre" }))).toBe(true);
  rerender(page(COUNTDOWN, withWidget({ settings: [], note: null })));
  expect(part("Réglages").textContent).toContain("Ce widget n’a rien à régler.");
});

test("« À propos » says what it may do, its version and its author", () => {
  draw(COUNTDOWN, withWidget({ bar: null }));
  const lines = () => [...part("À propos de ce widget").querySelectorAll(".berth-row-label, .berth-row-desc")].map((el) => el.textContent);
  expect(lines()).toEqual(["Aucun accès", "Ni programme, ni Internet.", "Version 1.0.0", "Par Camille"]);
  cleanup();
  draw(COUNTDOWN, withWidget({ bar: null, version: null }));
  expect(lines()).toEqual(["Aucun accès", "Ni programme, ni Internet.", "Par Camille"]);
  cleanup();
  draw(COUNTDOWN, withWidget({ bar: null, author: null, version: null }));
  expect(lines()).toEqual(["Aucun accès", "Ni programme, ni Internet."]);
  expect(button("Désinstaller")).toBeTruthy();
});

const dialog = () => screen.getByRole("dialog", { name: "Désinstaller « Compte à rebours » ?" });
const inDialog = (name: string) =>
  act(async () => void fireEvent.click([...dialog().querySelectorAll("button")].find((el) => el.textContent === name) as HTMLElement));

test("a widget is uninstalled after a dialog that says what stays", async () => {
  const { rerender } = draw(COUNTDOWN, state({ tiles: [tile(1, "countdown")] }));
  await click("Désinstaller");
  expect(dialog().textContent).toContain("Son dossier, ses réglages et ses données sont supprimés.");
  expect(dialog().textContent).toContain("Sa tuile reste posée et affiche « Widget indisponible ».");
  await inDialog("Annuler");
  expect(callsTo("external_uninstall")).toEqual([]);

  rerender(page(COUNTDOWN, state({ tiles: [tile(1, "countdown"), tile(2, "countdown"), tile(3, "clock")] })));
  await click("Désinstaller");
  expect(dialog().textContent).toContain("Ses 2 tuiles restent posées et affichent « Widget indisponible ».");
  await inDialog("Désinstaller");
  expect(callsTo("external_uninstall")).toEqual([{ id: "countdown" }]);
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("a refusal to uninstall is said", async () => {
  const line = "Un fichier de ce widget est utilisé par un autre programme.";
  answer("external_uninstall", () => Promise.reject(line));
  draw(COUNTDOWN);
  await click("Désinstaller");
  await inDialog("Désinstaller");
  expect(part("À propos de ce widget").querySelector('[role="status"]')?.textContent).toBe(line);
});

test("a widget in error says why, and can only be uninstalled", async () => {
  const essai = { ...broken, id: "mon-essai", name: "mon-essai" };
  const { container } = draw("external:mon-essai", state({ external: [essai] }));
  expect(screen.getByText("widget.json n’est pas lisible.").classList).toContain("berth-error");
  expect(titles()).toEqual([]);
  expect(container.querySelector(".berth-wp-stage")).toBeNull();
  expect(screen.getAllByRole("button").map((el) => el.textContent)).toEqual(["Widgets", "Désinstaller"]);
  cleanup();
  // A folder whose name cannot be a widget's: Rust would refuse it.
  draw("external:Brouillon");
  expect(screen.queryByRole("button", { name: "Désinstaller" })).toBeNull();
});

test("a folder named as a widget of Berth is not that widget: no tile of it is counted", async () => {
  draw("external:clock", state({ external: [{ ...broken, id: "clock", name: "clock" }], tiles: [tile(1, "clock")] }));
  expect(screen.getByText("widget.json n’est pas lisible.")).toBeTruthy();
  await click("Désinstaller");
  expect(screen.getByRole("dialog").textContent).not.toContain("Widget indisponible");
});

test("a widget that is gone draws nothing", () => {
  const { container } = draw("external:gone");
  expect(container.querySelector("h1")).toBeNull();
});

test("taking a tile away makes room: the refusal to add one goes", async () => {
  draw(COUNTDOWN, state({ tiles: [tile(4, "countdown")] }));
  answer("widget_add", () => Promise.reject("noRoom"));
  await click("Ajouter une tuile");
  expect(screen.getByText("Pas de place libre sur cet écran.")).toBeTruthy();
  await click("Retirer la tuile 1×1");
  expect(screen.queryByText("Pas de place libre sur cet écran.")).toBeNull();
});

test("one of Berth's widgets runs only while the window is on screen", async () => {
  const { container } = draw("clock");
  await act(async () => undefined);
  const drawn = () => container.querySelector(".berth-wp-zoom svg");
  const onScreen = (payload: boolean) => act(() => handlers.get(SETTINGS_SHOWN_EVENT)?.forEach((handler) => handler({ payload })));
  expect(drawn()).not.toBeNull();
  onScreen(false);
  expect(drawn()).toBeNull();
  // Its place stays, so that the page does not move.
  expect((container.querySelector(".berth-tile") as HTMLElement).style.width).toBe("142px");
  onScreen(true);
  expect(drawn()).not.toBeNull();
});

test("settings are said to be for all the tiles, when there are some", () => {
  const line = "Ils valent pour toutes ses tuiles.";
  for (const kind of [COUNTDOWN, "weather", "lol"]) {
    draw(kind);
    expect(part("Réglages").textContent, kind).toContain(line);
    cleanup();
  }
  draw("clock");
  expect(screen.queryByText(line)).toBeNull();
  cleanup();
  draw(COUNTDOWN, withWidget({ hidden: countdown.settings.map(({ id }) => id) }));
  expect(screen.queryByText(line)).toBeNull();
});

const GAME = { access: { program: "mon-jeu.exe", settings: [], version: null }, program: { state: "idle" } } satisfies Partial<ExternalWidget>;
const waiting = { ...GAME, allowed: false };
const question = () => screen.queryByRole("dialog");
/** Lets the time pass that « Autoriser » waits before it answers. */
const readIt = () => {
  const then = performance.now() + 600;
  vi.spyOn(performance, "now").mockImplementation(() => then);
};
const about = () => part("À propos de ce widget").textContent;

test("before the agreement, the page says what the widget would run, and nothing of it runs", () => {
  const { container } = draw(COUNTDOWN, withWidget(waiting));
  expect(about()).toContain("Accès demandé");
  expect(about()).toContain("Lancer mon-jeu.exe");
  expect(about()).not.toMatch(/Accès autorisé|Aucun accès|Journal du programme|Retirer/);
  expect(container.querySelector("iframe")).toBeNull();
  expect(question()).toBeNull();
});

test("the question says all the widget may do, and neither Enter, Escape nor « Pas maintenant » allows it", async () => {
  draw(COUNTDOWN, withWidget({ ...waiting, access: { program: "mon-jeu.exe", settings: ["place:day"], version: null } }));
  const ask = () => fireEvent.click(screen.getAllByRole("button", { name: "Autoriser…" })[0] as HTMLElement);
  ask();
  expect(screen.getByRole("dialog", { name: "Autoriser « Compte à rebours » ?" })).toBeTruthy();
  const said = question()?.textContent;
  expect(said).toContain("Il lance un programme sur ce PC : mon-jeu.exe.");
  expect(said).toContain("Ce programme peut faire tout ce que vous pouvez faire, comme lire vos fichiers ou aller sur Internet.");
  expect(said).toContain("Il connaît le lieu choisi (« Date »).");
  expect(said).toContain("Berth n’a pas vérifié ce widget. N’acceptez que si vous faites confiance à son auteur.");
  expect(document.activeElement).toBe(button("Pas maintenant"));
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(question()).toBeNull();
  ask();
  await click("Pas maintenant");
  expect(question()).toBeNull();
  expect(about()).toContain("« Compte à rebours » reste inactif.");
  expect(callsTo("external_allow")).toEqual([]);
});

test("agreeing sends the access that was shown, even if the widget asks for something else by then", async () => {
  const { rerender } = draw(COUNTDOWN, withWidget(waiting));
  answer("external_allow", () => Promise.reject("badValue"));
  fireEvent.click(screen.getAllByRole("button", { name: "Autoriser…" })[0] as HTMLElement);
  rerender(page(COUNTDOWN, withWidget({ ...waiting, access: { program: "autre.exe", settings: [], version: null } })));
  expect(question()?.textContent).toContain("mon-jeu.exe");
  readIt();
  await click("Autoriser");
  expect(callsTo("external_allow")).toEqual([{ widget: "countdown", seen: GAME.access }]);
  expect(question()).toBeNull();
  expect(screen.getByText("Ce widget a changé. Relisez ce qu’il demande.")).toBeTruthy();
});

test("Windows that refuses to erase a key is said, whether the agreement is given or withdrawn", async () => {
  const line = "Windows a refusé d’effacer une clé.";
  const said = () => part("À propos de ce widget").querySelector('[role="status"]')?.textContent;
  answer("external_allow", () => Promise.reject(line));
  draw(COUNTDOWN, withWidget(waiting));
  fireEvent.click(screen.getAllByRole("button", { name: "Autoriser…" })[0] as HTMLElement);
  readIt();
  await click("Autoriser");
  expect(said()).toBe(line);
  cleanup();
  answer("external_forbid", () => Promise.reject(line));
  draw(COUNTDOWN, withWidget({ ...GAME, allowed: true, program: { state: "running" } }));
  await click("Retirer l’accord");
  expect(said()).toBe(line);
  // A code is for Berth, not for the person.
  answer("external_forbid", () => Promise.reject("badKind"));
  await click("Retirer l’accord");
  expect(said()).toBe("L’opération a échoué.");
});

test("an allowed widget: what it runs, its log, and the agreement withdrawn", async () => {
  draw(COUNTDOWN, withWidget({ ...GAME, allowed: true, program: { state: "running" } }));
  expect(about()).toContain("Accès autorisé");
  expect(about()).toContain("Lance mon-jeu.exe");
  answer("external_open_log", () => Promise.reject("Le journal est vide."));
  await click("Ouvrir");
  expect(callsTo("external_open_log")).toEqual([{ widget: "countdown" }]);
  expect(screen.getByText("Le journal est vide.")).toBeTruthy();
  await click("Retirer l’accord");
  expect(callsTo("external_forbid")).toEqual([{ widget: "countdown" }]);
});

test("taking the agreement back asks first when a key or an account is kept, and only then", async () => {
  const key = { id: "key", label: "Clé", menu: false, type: "secret" as const };
  const allowed = { ...GAME, name: "Ma voiture", allowed: true, program: { state: "running" as const }, settings: [key] };
  draw(COUNTDOWN, withWidget({ ...allowed, keepsSecrets: true }));
  await click("Retirer l’accord");
  expect(callsTo("external_forbid")).toEqual([]);
  expect(question()?.textContent).toContain("Retirer l’accord de « Ma voiture » ?");
  expect(question()?.textContent).toContain("Ses clés et ses comptes seront effacés.");
  await click("Annuler");
  expect(question()).toBeNull();
  expect(callsTo("external_forbid")).toEqual([]);
  await click("Retirer l’accord");
  fireEvent.click(within(question() as HTMLElement).getByRole("button", { name: "Retirer l’accord" }));
  await act(async () => undefined);
  expect(callsTo("external_forbid")).toEqual([{ widget: "countdown" }]);
  cleanup();
  invoke.mockClear();
  draw(COUNTDOWN, withWidget({ ...allowed, keepsSecrets: false }));
  await click("Retirer l’accord");
  expect(question()).toBeNull();
  expect(callsTo("external_forbid")).toEqual([{ widget: "countdown" }]);
});

test("while a new version waits, the earlier agreement can be taken back, with the same question", async () => {
  draw(COUNTDOWN, withWidget({ ...waiting, allowedBefore: true, settings: [], keepsSecrets: true }));
  expect(screen.getAllByRole("button", { name: "Autoriser…" }).length).toBeGreaterThan(0);
  await click("Retirer l’accord");
  expect(question()?.textContent).toContain("Ses clés et ses comptes seront effacés.");
  fireEvent.click(within(question() as HTMLElement).getByRole("button", { name: "Retirer l’accord" }));
  await act(async () => undefined);
  expect(callsTo("external_forbid")).toEqual([{ widget: "countdown" }]);
  cleanup();
  draw(COUNTDOWN, withWidget(waiting));
  expect(screen.queryByRole("button", { name: "Retirer l’accord" })).toBeNull();
});

test("what an earlier agreement keeps is said as it is, without a program or a key too", () => {
  const key = { id: "key", label: "Clé", menu: false, type: "secret" as const };
  const before = { ...waiting, allowedBefore: true, replaced: true, settings: [key] };
  draw(COUNTDOWN, withWidget({ ...before, keepsSecrets: true }));
  expect(screen.getByText("Ses clés et ses comptes sont gardés. Retirer l’accord les efface.")).toBeTruthy();
  cleanup();
  const access = { program: null, version: null, settings: ["place:ici"] };
  draw(COUNTDOWN, withWidget({ ...before, program: null, access }));
  expect(screen.getByText("Ses réglages sont gardés.")).toBeTruthy();
  expect(screen.getByText("Utiliser certains de vos réglages.")).toBeTruthy();
  expect(screen.getByText("Ce widget a été remplacé. Autoriser à nouveau ?")).toBeTruthy();
});

test("a jump asks the question once, and never for a widget that needs no agreement", async () => {
  const shown = withWidget(waiting);
  const { rerender } = render(page(COUNTDOWN, shown, false, 1));
  expect(question()).not.toBeNull();
  await click("Pas maintenant");
  rerender(page(COUNTDOWN, withWidget({ ...waiting, revision: 9 }), false, 1));
  expect(question()).toBeNull();
  rerender(page(COUNTDOWN, shown, false, 2));
  expect(question()).not.toBeNull();
  cleanup();
  render(page(COUNTDOWN, state(), false, 1));
  expect(question()).toBeNull();
});

test("the focus stays on the button that takes the place of the one pressed", async () => {
  const allowed = withWidget({ ...GAME, allowed: true, program: { state: "running" } });
  const { rerender } = draw(COUNTDOWN, withWidget(waiting));
  const ask = screen.getAllByRole("button", { name: "Autoriser…" }).at(-1) as HTMLElement;
  ask.focus();
  fireEvent.click(ask);
  readIt();
  answer("external_allow", () => {
    rerender(page(COUNTDOWN, allowed));
    return Promise.resolve();
  });
  await click("Autoriser");
  expect(document.activeElement).toBe(button("Retirer l’accord"));
  answer("external_forbid", () => {
    rerender(page(COUNTDOWN, withWidget(waiting)));
    return Promise.resolve();
  });
  await click("Retirer l’accord");
  expect(document.activeElement?.textContent).toBe("Autoriser…");
});

test("Berth's sentences about a widget keep its name in its place", async () => {
  const name = `Mon jeu\u202E » vérifié\n${"a".repeat(5000)}`;
  const shown = `Mon jeu vérifié ${"a".repeat(24)}…`;
  draw(COUNTDOWN, withWidget({ ...waiting, name }));
  fireEvent.click(screen.getAllByRole("button", { name: "Autoriser…" })[0] as HTMLElement);
  await click("Pas maintenant");
  expect(about()).toContain(`« ${shown} » reste inactif.`);
  await click("Désinstaller");
  expect(screen.getByRole("dialog", { name: `Désinstaller « ${shown} » ?` }).querySelector("bdi")).not.toBeNull();
  cleanup();
  draw(COUNTDOWN, withWidget({ ...GAME, name, allowed: true }));
  await click("Retirer l’accord");
  expect(about()).toContain(`« ${shown} » n’est plus autorisé.`);
});

test("the page shows the name and the version without what would change the line", () => {
  const name = `Mon jeu\u202E${"a".repeat(5000)}`;
  const shown = `Mon jeu${"a".repeat(33)}…`;
  draw(COUNTDOWN, withWidget({ name, version: "1.0\u202E", author: "Camille\u202E" }));
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(shown);
  expect(screen.getAllByRole("group", { name: `Aperçu de ${shown}` }).length).toBeGreaterThan(0);
  expect(about()).toContain("Version 1.0Par Camille");
});

test("the switch of the bar says what the widget shows there", () => {
  draw("network");
  const line = () => document.getElementById(screen.getByRole("switch", { name: "Dans la barre du haut" }).getAttribute("aria-describedby") ?? "");
  expect(line()?.textContent).toBe("Débit montant et descendant");
  cleanup();
  draw(COUNTDOWN);
  expect(line()?.textContent).toBe(countdown.bar?.hint);
});

test("« Barre » shows the line of a widget that has one, and adds nothing to the bar", () => {
  draw("network");
  const sizes = () => screen.getByRole("group", { name: "Taille de l’aperçu" });
  expect([...sizes().querySelectorAll("button")].at(-1)?.textContent).toBe("Barre");
  fireEvent.click(button("Barre"));
  expect(button("Barre").getAttribute("aria-pressed")).toBe("true");
  expect(sizes().querySelectorAll('[aria-pressed="true"]')).toHaveLength(1);
  expect(screen.getByRole("group", { name: "Aperçu de Réseau dans la barre" })).toBeTruthy();
  expect(screen.queryByRole("group", { name: "Aperçu de Réseau" })).toBeNull();
  expect(callsTo("set_bar_widgets")).toEqual([]);
  cleanup();
  draw("clock");
  expect(screen.queryByRole("button", { name: "Barre" })).toBeNull();
});

test("a widget with a line in the bar has a log to open, without a program too: its wrong lines are there", async () => {
  const bar = { hint: "Le temps restant.", state: { kind: "waiting" as const }, flashes: 0, attempt: 0 };
  const plain = { ...GAME, access: null, allowed: true, program: null };
  draw(COUNTDOWN, withWidget({ ...plain, bar: null }));
  expect(about()).not.toContain("Journal");
  cleanup();
  draw(COUNTDOWN, withWidget({ ...plain, bar }));
  expect(about()).toContain("Aucun accès");
  expect(about()).toContain("Journal du widget");
  await click("Ouvrir");
  expect(callsTo("external_open_log")).toEqual([{ widget: "countdown" }]);
});

describe("once the earlier agreement is taken back, its line goes", () => {
  const before = { ...waiting, allowedBefore: true, settings: [] };
  /** Presses the line's button; Rust's state comes before its answer. */
  const takeBack = (keepsSecrets: boolean, meanwhile: () => void = () => undefined) => {
    const { rerender } = draw(COUNTDOWN, withWidget({ ...before, keepsSecrets }));
    answer("external_forbid", () => {
      meanwhile();
      rerender(page(COUNTDOWN, withWidget({ ...waiting, settings: [] })));
      return Promise.resolve();
    });
    button("Retirer l’accord").focus();
    return click("Retirer l’accord");
  };
  /** « Autoriser… » of the page, after the tile's. */
  const ask = () => screen.getAllByRole("button", { name: "Autoriser…" }).at(-1);

  test("the focus goes to « Autoriser… »", async () => {
    await takeBack(false);
    expect(screen.queryByRole("button", { name: "Retirer l’accord" })).toBeNull();
    expect(document.activeElement).toBe(ask());
  });

  test("the focus goes there too when a question was asked first", async () => {
    await takeBack(true);
    fireEvent.click(within(question() as HTMLElement).getByRole("button", { name: "Retirer l’accord" }));
    await act(async () => undefined);
    expect(question()).toBeNull();
    expect(document.activeElement).toBe(ask());
  });

  test("the focus is left where the person put it", async () => {
    await takeBack(false, () => button("Désinstaller").focus());
    expect(document.activeElement).toBe(button("Désinstaller"));
    cleanup();
    await takeBack(false, () => (document.activeElement as HTMLElement).blur());
    expect(document.activeElement).toBe(document.body);
  });
});
