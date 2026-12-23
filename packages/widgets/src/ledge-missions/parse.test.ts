import { expect, test } from "vitest";
import {
  calmLine,
  COLUMN_WORD,
  elides,
  fromSeat,
  KIND_WORD,
  minePhrase,
  parseMissions,
  phraseText,
  secondLine,
  STATE_TITLE,
  waitingLine,
  type MissionCard,
  type MissionsData,
} from "./parse";

const card = (over: Partial<MissionCard> = {}): MissionCard => ({
  id: "qitem-1",
  column: "mine",
  kind: "question",
  title: "Widget Missions OpenRig",
  seat: "pilot-lead",
  since: "2026-12-23T18:40:00Z",
  text: "Tu valides la maquette ?",
  news: false,
  ...over,
});
const counts = { mine: 1, waiting: 0, running: 0, delivered: 0 };
const value = (cards: unknown[]): unknown => ({ state: "ok", partial: false, counts, cards });

test("parseMissions refuses a wrong shape", () => {
  expect(parseMissions(undefined)).toBeNull();
  expect(parseMissions({ state: "broken", partial: false, counts, cards: [] })).toBeNull();
  expect(parseMissions({ state: "ok", partial: "no", counts, cards: [] })).toBeNull();
  expect(parseMissions({ state: "ok", partial: false, counts: { ...counts, mine: -1 }, cards: [] })).toBeNull();
  expect(parseMissions({ state: "ok", partial: false, counts: { mine: 1 }, cards: [] })).toBeNull();
  expect(parseMissions({ state: "ok", partial: false, counts, cards: null })).toBeNull();
  expect(parseMissions(value([{ ...card(), id: 3 }]))).toBeNull();
  expect(parseMissions(value([{ ...card(), news: null }]))).toBeNull();
  expect(parseMissions(value(["card"]))).toBeNull();
});

test("parseMissions keeps a valid value as is, every state included", () => {
  const data: MissionsData = { state: "ok", partial: true, counts, cards: [card(), card({ id: "b", seat: null, text: null })] };
  expect(parseMissions(data)).toEqual(data);
  for (const state of ["absent", "offline", "outdated", "stopped", "unreachable"]) {
    expect(parseMissions({ state, partial: false, counts, cards: [] })?.state).toBe(state);
  }
});

test("parseMissions drops a card of an unknown column or kind, keeps the others", () => {
  const raw = value([card({ id: "a" }), { ...card({ id: "b" }), column: "delivered" }, { ...card({ id: "c" }), kind: "nap" }, card({ id: "d" })]);
  expect(parseMissions(raw)?.cards.map((c) => c.id)).toEqual(["a", "d"]);
});

test("the words are Ledge Desktop's", () => {
  expect(COLUMN_WORD).toEqual({ mine: "À toi", waiting: "En attente", running: "En cours", delivered: "Livré" });
  expect(KIND_WORD).toEqual({
    question: "Question",
    permission: "Autorisation",
    team_choice: "Choix d’équipe",
    blocked: "Bloquée",
    held: "Attente prévue",
    stalled: "Sans activité",
    unclaimed: "À prendre",
    working: "",
  });
  expect(STATE_TITLE.offline).toBe("Ledge ne répond pas");
  expect(STATE_TITLE.outdated).toBe("Mettre Ledge à jour");
});

test("d’ before a vowel or y, accented or not, any case; never before h", () => {
  for (const seat of ["ops-lead", "Ops", "agent", "Émile", "écho", "ilot", "Ünit", "yann", "Yvo", "âme"]) expect(elides(seat)).toBe(true);
  for (const seat of ["harry", "Hugo", "dev-rust", "pilot-lead", "review-qa", "", "1bot", "-x"]) expect(elides(seat)).toBe(false);
  expect(fromSeat("ops-lead")).toBe("d’ops-lead");
  expect(fromSeat("Écho")).toBe("d’Écho");
  expect(fromSeat("hugo")).toBe("de hugo");
  expect(fromSeat("dev-rust")).toBe("de dev-rust");
});

test("a « À toi » card's phrase, with or without seat and text", () => {
  expect(phraseText(minePhrase(card()))).toBe("Question de pilot-lead : Tu valides la maquette ?");
  expect(phraseText(minePhrase(card({ seat: "ops-lead" })))).toBe("Question d’ops-lead : Tu valides la maquette ?");
  expect(phraseText(minePhrase(card({ kind: "permission", seat: "dev-rust", text: "Bash" })))).toBe("Autorisation de dev-rust : Bash");
  expect(phraseText(minePhrase(card({ kind: "permission", seat: "dev-rust", text: null })))).toBe("Autorisation de dev-rust");
  expect(phraseText(minePhrase(card({ kind: "team_choice", seat: null })))).toBe("Choix d’équipe : Tu valides la maquette ?");
  expect(phraseText(minePhrase(card({ seat: null, text: null })))).toBe("Question");
});

test("a waiting line: kind · seat, or the kind alone", () => {
  expect(waitingLine(card({ column: "waiting", kind: "unclaimed", seat: "dev-rust" }))).toBe("À prendre · dev-rust");
  expect(waitingLine(card({ column: "waiting", kind: "unclaimed", seat: null }))).toBe("À prendre");
});

test("the second line of a row, by column", () => {
  expect(secondLine(card({ column: "running", kind: "working", text: "Test de reprise" }))).toBe("Test de reprise");
  expect(secondLine(card({ column: "running", kind: "working", text: null }))).toBeNull();
  expect(secondLine(card({ column: "waiting", kind: "stalled", seat: "review-qa" }))).toBe("Sans activité · review-qa");
  expect(secondLine(card())).toBe("Tu valides la maquette ?");
  expect(secondLine(card({ kind: "permission", seat: "dev-rust", text: "Bash" }))).toBe("Autorisation de dev-rust : Bash");
  expect(secondLine(card({ text: null }))).toBe("Question de pilot-lead");
});

test("the bar's calm line, singular and plural", () => {
  const c = (running: number, waiting: number) => calmLine({ mine: 0, waiting, running, delivered: 3 });
  expect(c(4, 2)).toEqual({ count: 4, words: "missions en cours" });
  expect(c(1, 2)).toEqual({ count: 1, words: "mission en cours" });
  expect(c(0, 2)).toEqual({ count: 2, words: "missions en attente" });
  expect(c(0, 1)).toEqual({ count: 1, words: "mission en attente" });
  expect(c(0, 0)).toEqual({ count: null, words: "Aucune mission" });
});
