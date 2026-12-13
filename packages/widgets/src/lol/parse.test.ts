import { expect, test } from "vitest";
import { parseLol } from "./parse";

const game = (n: number) => ({
  championId: 103,
  champion: "Ahri",
  queueId: 420,
  durationS: 1860,
  kills: 8,
  deaths: 2,
  assists: 11,
  csPerMin: 7.8,
  win: n % 2 === 0,
});
const recent = { wins: 3, losses: 2, kda: 3.4, csPerMin: 7.1, results: [true, false, true, true, false] };
const empty = { rank: null, recent: { wins: 0, losses: 0, kda: null, csPerMin: null, results: [] }, games: [] };

/** A view as the Rust `LolView` serialises it: player Joueur1, solo Platinum II 64 LP, flex Gold IV 12 LP. */
const serialised = {
  state: "profile",
  player: "Joueur1",
  seenAt: 1_765_580_000_000,
  live: true,
  solo: { rank: { tier: "PLATINUM", division: "II", lp: 64, provisional: false }, recent, games: [game(0), game(1)] },
  flex: { rank: { tier: "GOLD", division: "IV", lp: 12, provisional: false }, recent, games: [game(0)] },
  all: { rank: null, recent, games: [game(0)] },
};

test("the serialised view of a Rust fixture is accepted as is", () => {
  expect(parseLol(serialised)).toEqual(serialised);
});

test("an unset view and an unranked, empty queue are accepted", () => {
  const unset = { ...serialised, state: "unset", player: null, seenAt: null, live: false, solo: empty, flex: empty, all: empty };
  expect(parseLol(unset)).toEqual(unset);
});

test("queue, inGame, and ended views are accepted with their payloads", () => {
  const queue = {
    ...serialised,
    state: "queue",
    queue: { queueId: 400, champSelect: false, elapsedS: 42, estimatedS: 90, roles: ["MIDDLE", "TOP"] },
  };
  expect(parseLol(queue)).toEqual(queue);

  const inGame = {
    ...serialised,
    state: "inGame",
    inGame: {
      championId: 136,
      champion: "Aurelion Sol",
      queueId: 400,
      gameMode: "CLASSIC",
      gameTimeS: 1245,
      level: 11,
      kills: 6,
      deaths: 2,
      assists: 8,
      cs: 148,
      vision: 19,
      allyKills: 14,
      enemyKills: 11,
      items: [6655, 3089],
    },
  };
  expect(parseLol(inGame)).toEqual(inGame);

  const ended = {
    ...serialised,
    state: "ended",
    ended: {
      win: true,
      queueId: 420,
      gameMode: "CLASSIC",
      championId: 136,
      champion: "Aurelion Sol",
      durationS: 1860,
      kills: 8,
      deaths: 2,
      assists: 11,
      cs: 192,
      vision: 24,
      items: [6655, 3089],
      lpDelta: 22,
      rankAfter: { tier: "PLATINUM", division: "II", lp: 86, provisional: false },
    },
  };
  expect(parseLol(ended)).toEqual(ended);
});

test("shapes that were not published are refused", () => {
  expect(parseLol(null)).toBeNull();
  expect(parseLol({})).toBeNull();
  expect(parseLol({ ...serialised, state: "queue" })).toBeNull();
  expect(parseLol({ ...serialised, state: "inGame" })).toBeNull();
  expect(parseLol({ ...serialised, state: "ended" })).toBeNull();
  expect(parseLol({ ...serialised, state: "other" })).toBeNull();
  const lpText = { ...serialised, solo: { ...serialised.solo, rank: { ...serialised.solo.rank, lp: "64" } } };
  expect(parseLol(lpText)).toBeNull();
  expect(parseLol({ ...serialised, solo: { ...serialised.solo, games: [{ ...game(0), win: "yes" }] } })).toBeNull();
  expect(parseLol({ ...serialised, flex: undefined })).toBeNull();
});
