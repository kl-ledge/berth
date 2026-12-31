import { minutesBefore } from "../sampleTime";
import type { LolData } from "./manifest";
import type { LolGame, LolQueueView } from "./parse";

const RANKED_SOLO = 420;

function game(championId: number, champion: string, minutes: number, score: [number, number, number], csPerMin: number, win: boolean): LolGame {
  const [kills, deaths, assists] = score;
  return { championId, champion, queueId: RANKED_SOLO, durationS: minutes * 60, kills, deaths, assists, csPerMin, win };
}

/**
 * A made-up ranked profile with its five newest games, for the gallery's preview.
 * @param now - The current time: the profile was read ten minutes before.
 * @returns The view and the solo queue.
 */
export function lolSample(now: Date): LolData {
  const games = [
    game(136, "Aurelion Sol", 31, [7, 3, 12], 7.4, true),
    game(84, "Akali", 25, [4, 6, 3], 6.1, false),
    game(40, "Janna", 37, [1, 2, 21], 1.2, true),
    game(246, "Qiyana", 28, [11, 4, 5], 6.8, true),
    game(53, "Blitzcrank", 23, [0, 7, 9], 0.9, false),
  ];
  // The five games above, newest first, then fifteen older ones: 12 wins of 20.
  const results = [...games.map((g) => g.win), ...[1, 1, 0, 0, 1, 1, 1, 0, 1, 0, 1, 0, 1, 1, 0].map((win) => win === 1)];
  const wins = results.filter(Boolean).length;
  const solo: LolQueueView = {
    rank: { tier: "GOLD", division: "II", lp: 64, provisional: false },
    recent: { wins, losses: results.length - wins, kda: 3.21, csPerMin: 5.4, results },
    games,
  };
  const flex: LolQueueView = { rank: null, recent: { wins: 0, losses: 0, kda: null, csPerMin: null, results: [] }, games: [] };
  const seenAt = minutesBefore(now, 10).getTime();
  return { view: { state: "profile", player: "Joueur1", seenAt, live: true, solo, flex, all: { ...solo, rank: null } }, queue: "solo" };
}
