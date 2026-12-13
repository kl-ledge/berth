import type { LolRank } from "./parse";

const TIERS: Record<string, string> = {
  IRON: "Fer",
  BRONZE: "Bronze",
  SILVER: "Argent",
  GOLD: "Or",
  PLATINUM: "Platine",
  EMERALD: "Émeraude",
  DIAMOND: "Diamant",
  MASTER: "Maître",
  GRANDMASTER: "Grand Maître",
  CHALLENGER: "Challenger",
};

const QUEUES: Record<number, string> = {
  420: "Solo",
  440: "Flex",
  450: "ARAM",
  2400: "ARAM",
  400: "Normale",
  430: "Normale",
  480: "Normale",
  490: "Normale",
  1700: "Arena",
};

const QUEUES_LONG: Record<number, string> = {
  420: "Classé solo",
  440: "Classé flex",
  450: "ARAM",
  2400: "ARAM",
  400: "Normale",
  430: "Normale",
  480: "Normale",
  490: "Normale",
  1700: "Arena",
};

const GAME_MODES: Record<string, string> = {
  CLASSIC: "Faille",
  ARAM: "ARAM",
  CHERRY: "Arena",
  SWIFTPLAY: "Partie rapide",
  ULTBOOK: "Grimoire",
  URF: "URF",
};

const ROLES: Record<string, string> = {
  TOP: "Top",
  JUNGLE: "Jungle",
  MIDDLE: "Mid",
  BOTTOM: "ADC",
  UTILITY: "Support",
  FILL: "Polyvalent",
};

const oneDecimal = new Intl.NumberFormat("fr-FR", { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const shortDate = new Intl.DateTimeFormat("fr-FR", { day: "numeric", month: "short" });

/**
 * The French name of a tier.
 * @param tier - The tier in capitals, as the client gives it.
 * @returns « Platine », « Grand Maître »…; an unknown tier comes back as received.
 */
export const tierLabel = (tier: string) => TIERS[tier] ?? tier;

/**
 * Whether a standing names a tier. An empty or `NONE` tier is no rank: the
 * source gives `null` for it, but a profile cached by an older build may not.
 * @param rank - The standing, `null` when unranked.
 * @returns `true` when the rank has a tier to show.
 */
export function hasTier<T extends Pick<LolRank, "tier">>(rank: T | null): rank is T {
  if (rank === null) return false;
  const tier = rank.tier.trim().toUpperCase();
  return tier !== "" && tier !== "NONE";
}

/**
 * A rank as text: tier and division, or the tier alone for the apex tiers
 * (their division is `null` or `NA`).
 * @param rank - The standing, `null` when unranked.
 * @returns « Platine II », « Maître », or « Non classé » (also for an empty tier).
 */
export function rankLabel(rank: Pick<LolRank, "tier" | "division"> | null): string {
  if (!hasTier(rank)) return "Non classé";
  const division = rank.division?.trim() ?? "";
  const bare = division === "" || division.toUpperCase() === "NA";
  return bare ? tierLabel(rank.tier) : `${tierLabel(rank.tier)} ${division}`;
}

/**
 * The short name of a queue.
 * @param queueId - The game's queue id.
 * @returns « Solo », « Flex », « ARAM », « Normale », « Arena », else « Autre ».
 */
export const queueLabel = (queueId: number) => QUEUES[queueId] ?? "Autre";

/**
 * The full French name of a queue, used in queue and champion select views.
 * @param queueId - The queue id, or `null` when unknown.
 * @returns « Classé solo », « Classé flex », « Normale », « ARAM », « Arena », else « League of Legends ».
 */
export const queueLongLabel = (queueId: number | null) => (queueId === null ? "League of Legends" : (QUEUES_LONG[queueId] ?? "Partie"));

/**
 * The French label of a live game or post-game queue, falling back to `gameMode`.
 * @param queueId - Queue id from the client session, when known.
 * @param gameMode - Game mode from the live client API, when known.
 * @returns « Solo », « Normale », « ARAM », « Faille »…
 */
export function matchQueueLabel(queueId: number | null, gameMode: string | null): string {
  if (queueId !== null) return queueLabel(queueId);
  if (gameMode !== null && gameMode !== "") return GAME_MODES[gameMode.toUpperCase()] ?? gameMode;
  return "Partie";
}

/**
 * The French name of a preferred lane / role.
 * @param role - Client position constant (`TOP`, `MIDDLE`, `UTILITY`, …).
 * @returns « Top », « Mid », « Support », …
 */
export const roleLabel = (role: string) => ROLES[role.toUpperCase()] ?? role;

const pad = (n: number) => String(n).padStart(2, "0");

/**
 * Elapsed or game duration formatted as `m:ss`.
 * @param seconds - Duration in seconds.
 * @returns e.g. `1:24`, `20:05`.
 */
export function clockLabel(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  const mins = Math.floor(s / 60);
  return `${mins}:${pad(s % 60)}`;
}

/**
 * LP difference formatted with an explicit sign.
 * @param delta - Signed LP change.
 * @returns e.g. `+22 LP`, `−18 LP`, `+0 LP`.
 */
export function lpDeltaLabel(delta: number): string {
  return delta >= 0 ? `+${delta} LP` : `−${Math.abs(delta)} LP`;
}

/**
 * When the profile was last read, relative to now.
 * @param seenAt - The read time, in ms since the epoch.
 * @param now - The current time.
 * @returns « Vu à 23:10 », « Vu hier à 23:10 » or « Vu le 3 déc. ».
 */
export function seenLabel(seenAt: number, now: Date): string {
  const seen = new Date(seenAt);
  const day = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const time = `${pad(seen.getHours())}:${pad(seen.getMinutes())}`;
  const ago = Math.round((day(now) - day(seen)) / 86_400_000);
  if (ago === 0) return `Vu à ${time}`;
  if (ago === 1) return `Vu hier à ${time}`;
  return `Vu le ${shortDate.format(seen)}`;
}

/**
 * A number with one decimal and a French comma.
 * @param n - The number.
 * @returns « 3,4 ».
 */
export const decimal = (n: number) => oneDecimal.format(n);
