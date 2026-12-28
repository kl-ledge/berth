// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext, type WidgetActions } from "../actions";
import type { WidgetSize } from "../snapshot";
import { dots, largeRows, largeSummary, Missions } from "./Missions";
import type { MissionCard, MissionCounts, MissionsData, MissionsState } from "./parse";

const now = new Date("2026-12-23T19:12:00Z");
const ago = (min: number) => new Date(now.getTime() - min * 60_000).toISOString();
const card = (over: Partial<MissionCard> & Pick<MissionCard, "id" | "title">): MissionCard => ({
  column: "mine",
  kind: "question",
  seat: "dev-rust",
  since: ago(6),
  text: null,
  news: false,
  ...over,
});
const bug = card({ id: "bug", title: "Bug de veille du panneau", kind: "permission", text: "Bash", since: ago(6) });
const widget = card({
  id: "widget",
  title: "Widget Missions OpenRig",
  seat: "pilot-lead",
  text: "Tu valides la maquette ?",
  news: true,
  since: ago(14),
});
const release = card({ id: "release", title: "Release v0.23.0", kind: "team_choice", seat: "pilot-lead", text: "Publier ?", since: ago(60) });
const spec = card({ id: "spec", title: "Spec du widget Missions", column: "waiting", kind: "unclaimed", since: ago(22) });
const dock = card({ id: "dock", title: "Rendus Windows du dock", column: "waiting", kind: "stalled", seat: "review-qa", since: ago(120) });
const run = (i: number, over: Partial<MissionCard> = {}) =>
  card({ id: `run${i}`, title: `En cours ${i}`, column: "running", kind: "working", text: `Fait ${i}`, since: ago(3 + i), ...over });
const zero: MissionCounts = { mine: 0, waiting: 0, running: 0, delivered: 0 };
/** The data with counts read from `cards` unless given. */
const ok = (cards: MissionCard[], counts: Partial<MissionCounts> = {}, partial = false): MissionsData => ({
  state: "ok",
  partial,
  counts: {
    mine: cards.filter((c) => c.column === "mine").length,
    waiting: cards.filter((c) => c.column === "waiting").length,
    running: cards.filter((c) => c.column === "running").length,
    delivered: 0,
    ...counts,
  },
  cards,
});
const only = (state: MissionsState): MissionsData => ({ state, partial: false, counts: zero, cards: [] });

function show(data: MissionsData | null, size: WidgetSize, send = vi.fn(() => Promise.resolve(null))) {
  const actions = { send } as unknown as WidgetActions;
  render(
    <WidgetActionsContext.Provider value={actions}>
      <Missions size={size} data={data} now={now} />
    </WidgetActionsContext.Provider>,
  );
  return send;
}

afterEach(cleanup);

test("the dots come from the counts, mine then waiting then running, at most 12", () => {
  expect(dots({ mine: 3, waiting: 2, running: 4, delivered: 5 })).toEqual([
    "mine",
    "mine",
    "mine",
    "waiting",
    "waiting",
    "running",
    "running",
    "running",
    "running",
  ]);
  expect(dots({ mine: 20, waiting: 3, running: 0, delivered: 0 })).toEqual(Array(12).fill("mine"));
  expect(dots({ mine: 7, waiting: 3, running: 12, delivered: 0 })).toHaveLength(12);
});

test("small counts what waits for you, the total on top, dots from the counts", () => {
  show(ok([bug, widget], { mine: 3, waiting: 2, running: 4 }), "small");
  expect(screen.getByText("3")).toBeTruthy();
  expect(screen.getByText("t’attendent")).toBeTruthy();
  expect(screen.getByText("9")).toBeTruthy();
  expect(document.querySelectorAll("[data-dot]")).toHaveLength(9);
});

test("small, one waits: singular", () => {
  show(ok([release, spec]), "small");
  expect(screen.getByText("t’attend")).toBeTruthy();
});

test("small without « À toi »: running, then waiting, no total", () => {
  show(ok([spec, dock, run(1), run(2), run(3), run(4)]), "small");
  expect(screen.getByText("4")).toBeTruthy();
  expect(screen.getByText("en cours · 2 en attente")).toBeTruthy();
  expect(screen.queryByText("6")).toBeNull();
  cleanup();
  show(ok([run(1)]), "small");
  expect(screen.getByText("en cours")).toBeTruthy();
  cleanup();
  show(ok([spec, dock]), "small");
  expect(screen.getByText("en attente")).toBeTruthy();
});

test("small with nothing open", () => {
  show(ok([], { delivered: 2 }), "small");
  expect(screen.getByText("Aucune mission")).toBeTruthy();
  expect(document.querySelectorAll("[data-dot]")).toHaveLength(0);
});

test("wide: header, three rows in order, seat · age, the last with +N from the counts", () => {
  const send = show(ok([bug, widget, release], { mine: 3, waiting: 2, running: 4 }), "wide");
  expect(screen.getByText("Missions · 9 ouvertes")).toBeTruthy();
  expect(screen.getByText("3 t’attendent")).toBeTruthy();
  const rows = screen.getAllByRole("button");
  expect(rows).toHaveLength(3);
  expect(rows[0]?.textContent).toBe("Bug de veille du panneaudev-rust · 6 min");
  expect(rows[1]?.textContent).toContain("pilot-lead · 14 min");
  expect(rows[2]?.textContent?.endsWith("pilot-lead · +6")).toBe(true);
  expect(screen.queryByText("nouveau")).toBeNull();
  fireEvent.click(rows[1]!);
  expect(send).toHaveBeenCalledWith("open", { id: "widget" });
});

test("wide: singular, calm, no seat, partial", () => {
  show(ok([release]), "wide");
  expect(screen.getByText("Missions · 1 ouverte")).toBeTruthy();
  expect(screen.getByText("1 t’attend")).toBeTruthy();
  cleanup();
  show(ok([{ ...spec, seat: null }, dock, run(1), run(2)]), "wide");
  expect(screen.getByText("rien ne t’attend")).toBeTruthy();
  expect(screen.getAllByRole("button")[0]?.textContent?.endsWith("Missions22 min")).toBe(true);
  expect(screen.getAllByRole("button")[2]?.textContent?.endsWith("dev-rust · +1")).toBe(true);
  cleanup();
  show(ok([run(1)], {}, true), "wide");
  expect(screen.getByText("Missions · lu en partie")).toBeTruthy();
});

test("wide with nothing open", () => {
  show(ok([]), "wide");
  expect(screen.getByText("Aucune mission")).toBeTruthy();
  expect(screen.getByText("Rien d’ouvert dans OpenRig.")).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
});

test("the large tile fits 6 rows, 3 under one card, 1 under two", () => {
  expect([largeRows(0), largeRows(1), largeRows(2)]).toEqual([6, 3, 1]);
});

test("the large header: zero parts left out, « lu en partie » first", () => {
  expect(largeSummary(ok([], { running: 4, waiting: 2 }))).toBe("4 en cours · 2 en attente");
  expect(largeSummary(ok([], { running: 2 }, true))).toBe("lu en partie · 2 en cours");
  expect(largeSummary(ok([], { waiting: 3 }))).toBe("3 en attente");
  expect(largeSummary(ok([], {}, true))).toBe("lu en partie");
  expect(largeSummary(ok([]))).toBe("");
});

const cards = () => screen.getAllByRole("button").filter((b) => "card" in b.dataset);
const rows = () => screen.getAllByRole("button").filter((b) => !("card" in b.dataset));

test("large: two cards with their phrases, one row with +N, the delivered foot", () => {
  show(ok([bug, widget, release, spec, dock, run(1)], { mine: 3, waiting: 2, running: 4, delivered: 5 }), "large");
  expect(screen.getByText("4 en cours · 2 en attente")).toBeTruthy();
  expect(screen.getByText("À toi · 3")).toBeTruthy();
  expect(cards()).toHaveLength(2);
  expect(cards()[0]?.textContent).toBe("Bug de veille du panneau6 minAutorisation de dev-rust : Bash");
  expect(cards()[1]?.textContent).toBe("Widget Missions OpenRignouveau14 minQuestion de pilot-lead : Tu valides la maquette ?");
  expect(rows()).toHaveLength(1);
  expect(rows()[0]?.textContent).toBe("Release v0.23.0+6Publier ?");
  expect(screen.getByText("Livré · 5")).toBeTruthy();
});

test("large: an authorisation without a tool, and d’ before a vowel", () => {
  show(
    ok([
      { ...bug, text: null },
      { ...widget, seat: "ops-lead" },
    ]),
    "large",
  );
  expect(cards()[0]?.textContent?.endsWith("Autorisation de dev-rust")).toBe(true);
  expect(cards()[1]?.textContent?.endsWith("Question d’ops-lead : Tu valides la maquette ?")).toBe(true);
});

test("large: one card, then three rows", () => {
  show(ok([release, spec, dock, run(1, { news: true }), run(2)], { running: 4, delivered: 5 }), "large");
  expect(screen.getByText("À toi · 1")).toBeTruthy();
  expect(cards()).toHaveLength(1);
  expect(rows().map((r) => r.textContent)).toEqual([
    "Spec du widget Missions22 minÀ prendre · dev-rust",
    "Rendus Windows du dock2 hSans activité · review-qa",
    "En cours 1nouveau+3Fait 1",
  ]);
});

test("large without « À toi »: six rows, the last with +N; no foot without delivered", () => {
  const all = [spec, dock, ...Array.from({ length: 6 }, (_, i) => run(i))];
  show(ok(all), "large");
  expect(screen.queryByText(/^À toi/)).toBeNull();
  expect(cards()).toHaveLength(0);
  expect(rows()).toHaveLength(6);
  expect(rows()[5]?.textContent).toContain("+2");
  expect(screen.queryByText(/Livré/)).toBeNull();
});

test("large keeps every row when they fit, with no +N", () => {
  show(ok([run(1), run(2, { text: null })], { delivered: 1 }, true), "large");
  expect(screen.getByText("lu en partie · 2 en cours")).toBeTruthy();
  expect(rows().map((r) => r.textContent)).toEqual(["En cours 14 minFait 1", "En cours 25 min"]);
});

test("a card and a row open their mission", () => {
  const send = show(ok([bug, spec]), "large");
  fireEvent.click(cards()[0]!);
  expect(send).toHaveBeenCalledWith("open", { id: "bug" });
  fireEvent.click(rows()[0]!);
  expect(send).toHaveBeenCalledWith("open", { id: "spec" });
});

test("large with nothing open offers the board and keeps « Livré »", () => {
  const send = show(ok([], { delivered: 2 }), "large");
  expect(screen.getByText("Aucune mission")).toBeTruthy();
  expect(screen.getByText("Livré · 2")).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Ouvrir les missions" }));
  expect(send).toHaveBeenCalledWith("open-board");
});

const notices: [Exclude<MissionsState, "ok">, string, string, string | null, string | null][] = [
  ["offline", "Ledge ne répond pas", "Le daemon ne tourne pas dans WSL. La tuile réessaie toutes les 30 s.", "Démarrer Ledge", "open-app"],
  ["stopped", "OpenRig ne tourne pas", "Le tableau revient dès qu’OpenRig redémarre.", "Ouvrir les missions", "open-board"],
  ["unreachable", "OpenRig injoignable", "Ledge n’arrive pas à lire OpenRig. Il réessaie de lui-même.", "Ouvrir les missions", "open-board"],
  ["outdated", "Mettre Ledge à jour", "Ce Ledge ne connaît pas encore le tableau des missions.", "Ouvrir Ledge", "open-app"],
  ["absent", "Ledge n’est pas installé", "Les missions OpenRig se lisent par Ledge Desktop.", null, null],
];

test.each(notices)("the %s notice in wide and large", (state, title, line, button, action) => {
  for (const size of ["wide", "large"] as const) {
    const send = show(only(state), size);
    expect(screen.getByText(title)).toBeTruthy();
    expect(screen.getByText(line)).toBeTruthy();
    if (button) {
      fireEvent.click(screen.getByRole("button", { name: button }));
      expect(send).toHaveBeenCalledWith(action);
    } else {
      expect(screen.queryByRole("button")).toBeNull();
    }
    cleanup();
  }
});

test.each(notices)("the %s notice in small: the title, a button only for offline and outdated", (state, title, line, button) => {
  show(only(state), "small");
  expect(screen.getByText(title)).toBeTruthy();
  expect(screen.queryByText(line)).toBeNull();
  const buttons = screen.queryAllByRole("button").map((b) => b.textContent);
  expect(buttons).toEqual(state === "offline" || state === "outdated" ? [button] : []);
});

test("null renders a placeholder in every size", () => {
  for (const size of ["small", "wide", "large"] as const) {
    show(null, size);
    expect(screen.getByText("…")).toBeTruthy();
    cleanup();
  }
});

test("the « À toi » cards are marked as cards inside a widget, the rows are not", () => {
  show(ok([bug, widget, spec]), "large");
  const cards = document.querySelectorAll(".berth-inset");
  expect(cards).toHaveLength(2);
  for (const each of cards) expect(each.hasAttribute("data-card")).toBe(true);
});
