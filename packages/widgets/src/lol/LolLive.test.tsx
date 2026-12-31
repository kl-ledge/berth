// @vitest-environment jsdom
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext } from "../actions";
import type { WidgetSize } from "../snapshot";
import { Lol } from "./Lol";
import type { LolEnded, LolInGame, LolQueueState, LolQueueView, LolView } from "./parse";

const now = new Date(2026, 11, 8, 9, 5);
const IMG = "data:image/png;base64,AAAA";
const SIZES: WidgetSize[] = ["small", "wide", "large"];

const emptyQueue: LolQueueView = { rank: null, recent: { wins: 0, losses: 0, kda: null, csPerMin: null, results: [] }, games: [] };
const baseView = (over: Partial<LolView> = {}): LolView => ({
  state: "profile",
  player: "Joueur1",
  seenAt: now.getTime(),
  live: true,
  solo: { ...emptyQueue, rank: { tier: "PLATINUM", division: "II", lp: 64, provisional: false } },
  flex: emptyQueue,
  all: emptyQueue,
  ...over,
});

const queueState = (over: Partial<LolQueueState> = {}): LolQueueState => ({
  queueId: 400,
  champSelect: false,
  elapsedS: 84,
  estimatedS: 105,
  roles: ["MIDDLE", "TOP"],
  ...over,
});

const inGameState = (over: Partial<LolInGame> = {}): LolInGame => ({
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
  items: [6655, 3089, 3020],
  ...over,
});

const endedState = (over: Partial<LolEnded> = {}): LolEnded => ({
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
  ...over,
});

function show(view: LolView, size: WidgetSize, reply: unknown = null) {
  const send = vi.fn<(name: string, payload?: unknown) => Promise<unknown>>(() => Promise.resolve(reply));
  const actions = { openWidgetSettings: () => undefined, mediaCommand: () => undefined, mediaArt: () => Promise.resolve(null), send };
  return {
    send,
    ...render(
      <WidgetActionsContext.Provider value={actions}>
        <Lol size={size} data={{ view, queue: "solo" }} now={now} />
      </WidgetActionsContext.Provider>,
    ),
  };
}

afterEach(cleanup);

test.each(SIZES)("renders normal matchmaking queue in the %s size", (size) => {
  const { container } = show(baseView({ state: "queue", queue: queueState() }), size);
  expect(screen.getByText("En file")).toBeTruthy();
  expect(screen.getByText("Normale")).toBeTruthy();
  expect(screen.getByText("1:24")).toBeTruthy();
  expect(container.querySelector("button")).toBeNull();
});

test.each(SIZES)("renders champion select with its French label in the %s size", (size) => {
  show(baseView({ state: "queue", queue: queueState({ champSelect: true, elapsedS: null, estimatedS: null }) }), size);
  expect(screen.getByText("Sélection des champions")).toBeTruthy();
  expect(screen.getAllByText("Normale").length).toBeGreaterThanOrEqual(1);
});

test.each(SIZES)("renders a live normal game in the %s size", (size) => {
  const { container } = show(baseView({ state: "inGame", inGame: inGameState() }), size);
  expect(screen.getByText("Aurelion Sol")).toBeTruthy();
  expect(screen.getByText("20:45")).toBeTruthy();
  expect(screen.getByText("6 / 2 / 8")).toBeTruthy();
  expect(container.querySelector("button")).toBeNull();
});

test("live game large view requests champion, splash, and item images", async () => {
  const { send } = show(baseView({ state: "inGame", inGame: inGameState() }), "large", IMG);
  await act(async () => undefined);
  expect(send).toHaveBeenCalledWith("image", { id: "splash:136" });
  expect(send).toHaveBeenCalledWith("image", { id: "champion:136" });
  expect(send).toHaveBeenCalledWith("image", { id: "item:6655" });
  expect(screen.getByTestId("lol-splash")).toBeTruthy();
  expect(screen.getAllByTestId("lol-item").length).toBe(3);
});

test.each(SIZES)("renders ranked post-game victory with LP delta in the %s size", (size) => {
  show(baseView({ state: "ended", ended: endedState() }), size);
  expect(screen.getByText("Victoire")).toBeTruthy();
  expect(screen.getByText("+22 LP")).toBeTruthy();
  expect(screen.getByText("Aurelion Sol")).toBeTruthy();
  expect(screen.getByText("Platine II · 86 LP")).toBeTruthy();
});

test.each(SIZES)("renders normal post-game defeat without LP in the %s size", (size) => {
  show(baseView({ state: "ended", ended: endedState({ win: false, queueId: 400, lpDelta: null, rankAfter: null }) }), size);
  expect(screen.getByText("Défaite")).toBeTruthy();
  expect(screen.queryByText(/LP/)).toBeNull();
  expect(screen.getByText("8 / 2 / 11")).toBeTruthy();
});

test("promotion shows the new rank without LP delta", () => {
  show(
    baseView({
      state: "ended",
      ended: endedState({ lpDelta: null, rankAfter: { tier: "PLATINUM", division: "I", lp: 12, provisional: false } }),
    }),
    "wide",
  );
  expect(screen.getByText("Platine I · 12 LP")).toBeTruthy();
  expect(screen.queryByText(/\+\d+ LP/)).toBeNull();
});

test("the roles are marked as cards inside a widget, the teams' score as a track", () => {
  show(baseView({ state: "queue", queue: queueState() }), "large");
  expect(document.querySelectorAll(".berth-inset")).toHaveLength(2);
  cleanup();
  show(baseView({ state: "inGame", inGame: inGameState() }), "large");
  expect(document.querySelectorAll(".berth-track")).toHaveLength(1);
});

test("the splash is marked as a backdrop, which a tile without a background leaves out", async () => {
  show(baseView({ state: "inGame", inGame: inGameState() }), "wide", IMG);
  await act(async () => undefined);
  expect(screen.getByTestId("lol-splash").className).toBe("berth-backdrop");
});

test("the text over the splash takes the ink the window's sheet gives it, light by default", async () => {
  show(baseView({ state: "inGame", inGame: inGameState() }), "wide", IMG);
  await act(async () => undefined);
  const texts = [...document.querySelectorAll<HTMLElement>(".berth-tile *")].filter((e) => e.style.color.startsWith("var(--splash-ink,"));
  expect(texts.length).toBeGreaterThan(0);
  expect(texts[0]?.style.color).toBe("var(--splash-ink, #f3eee6)");
});
