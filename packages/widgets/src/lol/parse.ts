import { isRecord } from "../guardBasics";

/** A ranked standing (mirror of the Rust `berth_core::lol::Rank`). */
export interface LolRank {
  /** Tier in capitals (`PLATINUM`, `MASTER`). */
  tier: string;
  /** Division `I` to `IV`; `null` (or `NA`) for the apex tiers. */
  division: string | null;
  /** League points. */
  lp: number;
  /** Still in placement games. */
  provisional: boolean;
}

/** One finished game (mirror of the Rust `Game`). */
export interface LolGame {
  championId: number;
  /** Champion name, or its id when the name is unknown. */
  champion: string;
  queueId: number;
  durationS: number;
  kills: number;
  deaths: number;
  assists: number;
  csPerMin: number;
  win: boolean;
}

/** The averages over the newest games (mirror of the Rust `Recent`). */
export interface LolRecent {
  wins: number;
  losses: number;
  kda: number | null;
  csPerMin: number | null;
  /** True for a win, newest first, at most 20. */
  results: boolean[];
}

/** What the tile shows for one queue, or for all of them (mirror of the Rust `QueueView`). */
export interface LolQueueView {
  rank: LolRank | null;
  recent: LolRecent;
  /** The newest games, at most 5. */
  games: LolGame[];
}

/** Matchmaking or champion select state (mirror of the Rust `QueueState`). */
export interface LolQueueState {
  queueId: number | null;
  champSelect: boolean;
  elapsedS: number | null;
  estimatedS: number | null;
  roles: string[];
}

/** Live game snapshot (mirror of the Rust `InGame`). */
export interface LolInGame {
  championId: number | null;
  champion: string;
  queueId: number | null;
  gameMode: string | null;
  gameTimeS: number;
  level: number;
  kills: number;
  deaths: number;
  assists: number;
  cs: number;
  vision: number;
  allyKills: number;
  enemyKills: number;
  items: number[];
}

/** Post-game summary (mirror of the Rust `Ended`). */
export interface LolEnded {
  win: boolean | null;
  queueId: number | null;
  gameMode: string | null;
  championId: number | null;
  champion: string;
  durationS: number;
  kills: number;
  deaths: number;
  assists: number;
  cs: number;
  vision: number | null;
  items: number[];
  lpDelta: number | null;
  rankAfter: LolRank | null;
}

/** What the League source publishes (mirror of the Rust `LolView`). */
export interface LolView {
  state: "unset" | "profile" | "queue" | "inGame" | "ended";
  /** The player's display name. */
  player: string | null;
  /** When the profile was read, in ms since the epoch. */
  seenAt: number | null;
  /** The client is reachable; false when the profile comes from the cache. */
  live: boolean;
  solo: LolQueueView;
  flex: LolQueueView;
  all: LolQueueView;
  /** Present when `state` is `"queue"`. */
  queue?: LolQueueState;
  /** Present when `state` is `"inGame"`. */
  inGame?: LolInGame;
  /** Present when `state` is `"ended"`. */
  ended?: LolEnded;
}

const isNumber = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const isNumberOrNull = (v: unknown): v is number | null => v === null || isNumber(v);
const isText = (v: unknown): v is string | null => v === null || typeof v === "string";
const isBoolOrNull = (v: unknown): v is boolean | null => v === null || typeof v === "boolean";
const isStringArray = (v: unknown): v is string[] => Array.isArray(v) && v.every((s) => typeof s === "string");
const isNumberArray = (v: unknown): v is number[] => Array.isArray(v) && v.every(isNumber);

function parseRank(raw: unknown): LolRank | null | undefined {
  if (raw === null) return null;
  if (!isRecord(raw)) return undefined;
  const { tier, division, lp, provisional } = raw;
  if (typeof tier !== "string" || !isText(division) || !isNumber(lp) || typeof provisional !== "boolean") return undefined;
  return { tier, division, lp, provisional };
}

function parseGame(raw: unknown): LolGame | null {
  if (!isRecord(raw)) return null;
  const { championId, champion, queueId, durationS, kills, deaths, assists, csPerMin, win } = raw;
  if (typeof champion !== "string" || typeof win !== "boolean") return null;
  if (![championId, queueId, durationS, kills, deaths, assists, csPerMin].every(isNumber)) return null;
  return { championId, champion, queueId, durationS, kills, deaths, assists, csPerMin, win } as LolGame;
}

function parseRecent(raw: unknown): LolRecent | null {
  if (!isRecord(raw)) return null;
  const { wins, losses, kda, csPerMin, results } = raw;
  if (!isNumber(wins) || !isNumber(losses) || !isNumberOrNull(kda) || !isNumberOrNull(csPerMin)) return null;
  if (!Array.isArray(results) || !results.every((r) => typeof r === "boolean")) return null;
  return { wins, losses, kda, csPerMin, results: results as boolean[] };
}

function parseQueueView(raw: unknown): LolQueueView | null {
  if (!isRecord(raw)) return null;
  const rank = parseRank(raw.rank);
  const recent = parseRecent(raw.recent);
  if (rank === undefined || recent === null || !Array.isArray(raw.games)) return null;
  const games = raw.games.map(parseGame);
  if (games.some((g) => g === null)) return null;
  return { rank, recent, games: games as LolGame[] };
}

function parseQueueState(raw: unknown): LolQueueState | null {
  if (!isRecord(raw)) return null;
  const { queueId, champSelect, elapsedS, estimatedS, roles } = raw;
  if (!isNumberOrNull(queueId) || typeof champSelect !== "boolean") return null;
  if (!isNumberOrNull(elapsedS) || !isNumberOrNull(estimatedS) || !isStringArray(roles)) return null;
  return { queueId, champSelect, elapsedS, estimatedS, roles };
}

function parseInGame(raw: unknown): LolInGame | null {
  if (!isRecord(raw)) return null;
  const { championId, champion, queueId, gameMode, gameTimeS, level, kills, deaths, assists, cs, vision, allyKills, enemyKills, items } = raw;
  if (!isNumberOrNull(championId) || typeof champion !== "string" || !isNumberOrNull(queueId) || !isText(gameMode)) return null;
  if (![gameTimeS, level, kills, deaths, assists, cs, vision, allyKills, enemyKills].every(isNumber) || !isNumberArray(items)) return null;
  return { championId, champion, queueId, gameMode, gameTimeS, level, kills, deaths, assists, cs, vision, allyKills, enemyKills, items } as LolInGame;
}

function parseEnded(raw: unknown): LolEnded | null {
  if (!isRecord(raw)) return null;
  const { win, queueId, gameMode, championId, champion, durationS, kills, deaths, assists, cs, vision, items, lpDelta } = raw;
  const rankAfter = parseRank(raw.rankAfter);
  if (rankAfter === undefined || !isBoolOrNull(win) || !isNumberOrNull(queueId) || !isText(gameMode)) return null;
  if (!isNumberOrNull(championId) || typeof champion !== "string" || !isNumberOrNull(vision) || !isNumberOrNull(lpDelta)) return null;
  if (![durationS, kills, deaths, assists, cs].every(isNumber) || !isNumberArray(items)) return null;
  return { win, queueId, gameMode, championId, champion, durationS, kills, deaths, assists, cs, vision, items, lpDelta, rankAfter } as LolEnded;
}

/**
 * Checks the raw entry of the League widget.
 * @param raw - The value of `snapshot.widgets.lol`.
 * @returns The view, or `null` when it does not have a published shape.
 */
export function parseLol(raw: unknown): LolView | null {
  if (!isRecord(raw)) return null;
  const { state, player, seenAt, live } = raw;
  if (state !== "unset" && state !== "profile" && state !== "queue" && state !== "inGame" && state !== "ended") return null;
  if (!isText(player) || !isNumberOrNull(seenAt) || typeof live !== "boolean") return null;
  const solo = parseQueueView(raw.solo);
  const flex = parseQueueView(raw.flex);
  const all = parseQueueView(raw.all);
  if (solo === null || flex === null || all === null) return null;
  const base: LolView = { state, player, seenAt, live, solo, flex, all };
  if (state === "queue") {
    const queue = parseQueueState(raw.queue);
    return queue === null ? null : { ...base, queue };
  }
  if (state === "inGame") {
    const inGame = parseInGame(raw.inGame);
    return inGame === null ? null : { ...base, inGame };
  }
  if (state === "ended") {
    const ended = parseEnded(raw.ended);
    return ended === null ? null : { ...base, ended };
  }
  return base;
}
