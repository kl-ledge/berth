import { isNullableString, isRecord } from "../guardBasics";

/** What the missions source publishes about Ledge and OpenRig. */
export type MissionsState = "ok" | "absent" | "offline" | "outdated" | "stopped" | "unreachable";

/** The board columns a published card can be in (`delivered` is only counted). */
export type MissionColumn = "mine" | "waiting" | "running";

/** The card kinds a published card can have (`delivered`, `denied`, `canceled` stay in « Livré »). */
export type MissionKind = "question" | "permission" | "team_choice" | "blocked" | "held" | "stalled" | "unclaimed" | "working";

/** One open card of the OpenRig Missions board. */
export interface MissionCard {
  /** The card's raw id, sent back with `open`. */
  id: string;
  column: MissionColumn;
  kind: MissionKind;
  /** The mission's title, at most 120 characters. */
  title: string;
  /** The seat that holds the card, without `@rig`; `null` without a holder. */
  seat: string | null;
  /** Since when the card is in its column (ISO 8601). */
  since: string;
  /** The secondary line: the question (mine), the tool (permission) or the fact (running). */
  text: string | null;
  /** Whether the card carries news the user has not read. */
  news: boolean;
}

/** How many cards each column holds, before any cut. */
export interface MissionCounts {
  mine: number;
  waiting: number;
  running: number;
  delivered: number;
}

/** What the `ledge-missions` source publishes (mirror of the Rust payload). */
export interface MissionsData {
  state: MissionsState;
  /** Whether Ledge read only part of the board. */
  partial: boolean;
  counts: MissionCounts;
  /** Mine first, then waiting, then running; oldest first in each. */
  cards: MissionCard[];
}

const STATES: readonly unknown[] = ["ok", "absent", "offline", "outdated", "stopped", "unreachable"];
const COLUMNS: readonly unknown[] = ["mine", "waiting", "running"];
const KINDS: readonly unknown[] = ["question", "permission", "team_choice", "blocked", "held", "stalled", "unclaimed", "working"];

/** The French word of each column, as Ledge Desktop's board writes it. */
export const COLUMN_WORD: Record<MissionColumn | "delivered", string> = {
  mine: "À toi",
  waiting: "En attente",
  running: "En cours",
  delivered: "Livré",
};

/** The French word of each card kind, as Ledge Desktop's board writes it; `working` has none. */
export const KIND_WORD: Record<MissionKind, string> = {
  question: "Question",
  permission: "Autorisation",
  team_choice: "Choix d’équipe",
  blocked: "Bloquée",
  held: "Attente prévue",
  stalled: "Sans activité",
  unclaimed: "À prendre",
  working: "",
};

const isString = (v: unknown): v is string => typeof v === "string";
const isCount = (v: unknown): v is number => typeof v === "number" && Number.isInteger(v) && v >= 0;

function isCounts(v: unknown): v is MissionCounts {
  return isRecord(v) && isCount(v.mine) && isCount(v.waiting) && isCount(v.running) && isCount(v.delivered);
}

function isCard(v: Record<string, unknown>): boolean {
  return (
    isString(v.id) && isString(v.title) && isNullableString(v.seat) && isString(v.since) && isNullableString(v.text) && typeof v.news === "boolean"
  );
}

/**
 * Checks the raw entry of the ledge-missions widget.
 * @param raw - The value of `snapshot.widgets["ledge-missions"]`.
 * @returns The data, or `null` when it does not have the published shape. A card of an unknown
 * column or kind is dropped; any other malformed card refuses the whole value.
 */
export function parseMissions(raw: unknown): MissionsData | null {
  if (!isRecord(raw) || !STATES.includes(raw.state) || typeof raw.partial !== "boolean" || !isCounts(raw.counts)) return null;
  if (!Array.isArray(raw.cards)) return null;
  const cards: MissionCard[] = [];
  for (const entry of raw.cards) {
    if (!isRecord(entry)) return null;
    if (!COLUMNS.includes(entry.column) || !KINDS.includes(entry.kind)) continue;
    if (!isCard(entry)) return null;
    const { id, column, kind, title, seat, since, text, news } = entry as unknown as MissionCard;
    cards.push({ id, column, kind, title, seat, since, text, news });
  }
  const { mine, waiting, running, delivered } = raw.counts;
  return { state: raw.state as MissionsState, partial: raw.partial, counts: { mine, waiting, running, delivered }, cards };
}

/**
 * The open missions: mine, waiting and running, from the counts.
 * @param counts - The published counts.
 * @returns Their sum.
 */
export function openCount(counts: MissionCounts): number {
  return counts.mine + counts.waiting + counts.running;
}

/**
 * The cards waiting for the user, in published order.
 * @param data - The parsed data.
 * @returns The `mine` cards.
 */
export function mine(data: MissionsData): MissionCard[] {
  return data.cards.filter((c) => c.column === "mine");
}

/**
 * Picks the singular or the plural.
 * @param n - The count.
 * @param one - The word for 1 (and 0 is plural).
 * @param many - The word otherwise.
 * @returns `one` when `n` is 1.
 */
export function plural(n: number, one: string, many: string): string {
  return n === 1 ? one : many;
}

/**
 * Whether French elides « de » before `word`: its first letter is a vowel or y, accented or
 * not, in any case; never h.
 * @param word - A seat name.
 * @returns `true` for « d’ ».
 */
export function elides(word: string): boolean {
  const first = word
    .charAt(0)
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase();
  return "aeiouy".includes(first) && first !== "";
}

/**
 * « de <seat> » or « d’<seat> ».
 * @param seat - The seat name.
 * @returns The phrase.
 */
export function fromSeat(seat: string): string {
  return elides(seat) ? `d’${seat}` : `de ${seat}`;
}

/** A card's phrase in parts, so the view can weigh the kind and grey the seat. */
export interface Phrase {
  /** The kind's word (« Question »). */
  kind: string;
  /** « de dev-rust » or « d’ops-lead »; `null` without a seat. */
  seat: string | null;
  /** The text after « : »; `null` without one. */
  text: string | null;
}

/**
 * The phrase of a « À toi » card, in parts.
 * @param card - A `mine` card.
 * @returns Kind, seat and text.
 */
export function minePhrase(card: MissionCard): Phrase {
  return { kind: KIND_WORD[card.kind], seat: card.seat === null ? null : fromSeat(card.seat), text: card.text };
}

/**
 * A phrase as one string: « Question de dev-rust : … », « Autorisation de dev-rust »,
 * « Question : … » or « Question ».
 * @param p - The phrase's parts.
 * @returns The French sentence.
 */
export function phraseText(p: Phrase): string {
  const head = p.seat === null ? p.kind : `${p.kind} ${p.seat}`;
  return p.text === null ? head : `${head} : ${p.text}`;
}

/**
 * The secondary line of a waiting row: « À prendre · dev-rust », or the kind alone.
 * @param card - A `waiting` card.
 * @returns The line.
 */
export function waitingLine(card: MissionCard): string {
  const kind = KIND_WORD[card.kind];
  return card.seat === null ? kind : `${kind} · ${card.seat}`;
}

/**
 * The secondary line of a row in the large tile, by column: the question of a « À toi » card
 * (the whole phrase for an authorisation, whose text is only a tool's name, or when there is no
 * question), « nature · siège » when waiting, the fact when running.
 * @param card - Any published card.
 * @returns The line, or `null` when there is nothing to show.
 */
export function secondLine(card: MissionCard): string | null {
  if (card.column === "waiting") return waitingLine(card);
  if (card.column === "running") return card.text;
  if (card.kind === "permission" || card.text === null) return phraseText(minePhrase(card));
  return card.text;
}

/**
 * The bar's calm line when nothing waits for the user.
 * @param counts - The published counts.
 * @returns The count to show (`null`: none) and its words.
 */
export function calmLine(counts: MissionCounts): { count: number | null; words: string } {
  if (counts.running > 0) return { count: counts.running, words: plural(counts.running, "mission en cours", "missions en cours") };
  if (counts.waiting > 0) return { count: counts.waiting, words: plural(counts.waiting, "mission en attente", "missions en attente") };
  return { count: null, words: "Aucune mission" };
}

/** The title of each state but `ok`, as the tile and the bar write it. */
export const STATE_TITLE: Record<Exclude<MissionsState, "ok">, string> = {
  absent: "Ledge n’est pas installé",
  offline: "Ledge ne répond pas",
  outdated: "Mettre Ledge à jour",
  stopped: "OpenRig ne tourne pas",
  unreachable: "OpenRig injoignable",
};
