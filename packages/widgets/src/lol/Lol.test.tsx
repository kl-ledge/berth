// @vitest-environment jsdom
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { WidgetActionsContext } from "../actions";
import type { WidgetSize } from "../snapshot";
import { Lol } from "./Lol";
import type { LolData } from "./manifest";
import { lolManifest } from "./manifest";
import type { LolGame, LolQueueView, LolView } from "./parse";

const now = new Date(2026, 11, 8, 9, 5);
const IMG = "data:image/png;base64,AAAA";

const game = (champion: string, over: Partial<LolGame> = {}): LolGame => ({
  championId: 103,
  champion,
  queueId: 420,
  durationS: 1860,
  kills: 8,
  deaths: 2,
  assists: 11,
  csPerMin: 7.8,
  win: true,
  ...over,
});
const five = ["Ahri", "Orianna", "Zed", "Lux", "Jinx"].map((c, i) => game(c, { win: i !== 1 }));
const recent = (wins: number, losses: number, results: boolean[]) => ({ wins, losses, kda: 3.44, csPerMin: 7.1, results });
const queue = (rank: LolQueueView["rank"], r = recent(3, 2, [true, false, true, true, false]), games: LolGame[] = five): LolQueueView => ({
  rank,
  recent: r,
  games,
});
const none: LolQueueView = { rank: null, recent: { wins: 0, losses: 0, kda: null, csPerMin: null, results: [] }, games: [] };

const profile = (over: Partial<LolView> = {}): LolView => ({
  state: "profile",
  player: "Joueur1",
  seenAt: new Date(2026, 11, 7, 23, 10).getTime(),
  live: true,
  solo: queue({ tier: "PLATINUM", division: "II", lp: 64, provisional: false }),
  flex: queue({ tier: "GOLD", division: "IV", lp: 12, provisional: false }, recent(1, 0, [true]), [game("Ashe")]),
  all: queue(null, recent(4, 1, [true, true, false, true, true]), [game("Vi", { queueId: 450 }), game("Teemo", { queueId: 440 })]),
  ...over,
});

function show(view: LolView | null, size: WidgetSize, q: LolData["queue"] = "solo", reply: unknown = null) {
  const send = vi.fn<(name: string, payload?: unknown) => Promise<unknown>>(() => Promise.resolve(reply));
  const actions = { openWidgetSettings: () => undefined, mediaCommand: () => undefined, mediaArt: () => Promise.resolve(null), send };
  return {
    send,
    ...render(
      <WidgetActionsContext.Provider value={actions}>
        <Lol size={size} data={{ view, queue: q }} now={now} />
      </WidgetActionsContext.Provider>,
    ),
  };
}

afterEach(cleanup);

const SIZES: WidgetSize[] = ["small", "wide", "large"];

test.each(SIZES)("renders the empty state in the %s size", (size) => {
  show(null, size);
  expect(screen.getByText("League of Legends")).toBeTruthy();
  expect(screen.getByText("Ouvrir le client League of Legends une fois pour lier le profil.")).toBeTruthy();
});

test.each(SIZES)("an unset view reads the same in the %s size", (size) => {
  show(profile({ state: "unset", solo: none, flex: none, all: none, player: null, seenAt: null }), size);
  expect(screen.getByText("Ouvrir le client League of Legends une fois pour lier le profil.")).toBeTruthy();
});

test("the manifest reads the view and the chosen queue", () => {
  expect(lolManifest.name).toBe("League of Legends");
  expect(lolManifest.sizes).toEqual(["small", "wide", "large"]);
  const snapshot = { widgets: { lol: null }, settings: { lol: { queue: "flex" } } } as never;
  expect(lolManifest.select(snapshot)).toEqual({ view: null, queue: "flex" });
});

test.each(SIZES)("shows the solo rank, points and caption in the %s size", (size) => {
  show(profile(), size);
  expect(screen.getByText("Platine II")).toBeTruthy();
  expect(screen.getByText("64")).toBeTruthy();
  expect(screen.getByText(/Classé solo/)).toBeTruthy();
});

test.each(SIZES)("the flex setting shows the flex rank in the %s size", (size) => {
  show(profile(), size, "flex");
  expect(screen.getByText("Or IV")).toBeTruthy();
  expect(screen.getByText("12")).toBeTruthy();
  expect(screen.getByText(/Classé flex/)).toBeTruthy();
  expect(screen.queryByText("Platine II")).toBeNull();
});

test("small has the last five results and neither the name nor the sight", () => {
  show(profile({ live: false }), "small");
  expect(screen.getByRole("img", { name: "Les cinq dernières : 3 victoires, 2 défaites" })).toBeTruthy();
  expect(screen.queryByText("Joueur1")).toBeNull();
  expect(screen.queryByText(/Vu /)).toBeNull();
});

test("wide shows the win rate, the real count, KDA and the name", () => {
  show(profile(), "wide");
  expect(screen.getByText("60 %")).toBeTruthy();
  expect(screen.getByText("5 dernières en solo")).toBeTruthy();
  expect(screen.getByText("3 V · 2 D")).toBeTruthy();
  expect(screen.getByText("KDA 3,4 · 7,1 CS/min")).toBeTruthy();
  expect(screen.getByText("Joueur1")).toBeTruthy();
});

test.each(["wide", "large"] as const)("a closed client shows when the profile was read in the %s size", (size) => {
  show(profile({ live: false }), size);
  expect(screen.getByText(/Vu hier à 23:10/)).toBeTruthy();
  expect(screen.queryByText(/Joueur1/)).toBeNull();
});

test.each(SIZES)("a queue without a game nor rank shows Non classé and every queue's data in the %s size", (size) => {
  show(profile({ solo: none }), size);
  expect(screen.getByText("Non classé")).toBeTruthy();
  expect(screen.getByText(/Classé solo/)).toBeTruthy();
  expect(screen.queryByText("LP")).toBeNull();
  expect(document.body.textContent).not.toMatch(/NaN|Infinity/);
  if (size === "large") {
    expect(screen.getByText("ARAM · 31 min")).toBeTruthy();
    expect(screen.getByText("Flex · 31 min")).toBeTruthy();
    expect(screen.getByText("80 %")).toBeTruthy();
  }
});

test.each(SIZES)("an account with nothing at all shows no rate and no NaN in the %s size", (size) => {
  show(profile({ solo: none, all: none }), size);
  expect(screen.getByText("Non classé")).toBeTruthy();
  expect(screen.queryByText(/%/)).toBeNull();
  expect(document.body.textContent).not.toMatch(/NaN|Infinity/);
});

const blank = { tier: "", division: null, lp: 0, provisional: true };

test.each(SIZES)("a rank with an empty tier reads Non classé, without LP, in the %s size", (size) => {
  const { container } = show(profile({ solo: queue(blank) }), size);
  expect(screen.getByText("Non classé")).toBeTruthy();
  expect(screen.queryByText("LP")).toBeNull();
  expect(screen.queryByText("0")).toBeNull();
  expect(container.textContent).not.toMatch(/0 LP/);
  expect(screen.getByText(/Classé solo/)).toBeTruthy();
});

test.each(SIZES)("a rank with an empty tier and no game falls back to every queue in the %s size", (size) => {
  show(profile({ solo: queue(blank, recent(0, 0, []), []) }), size);
  expect(screen.getByText("Non classé")).toBeTruthy();
  expect(screen.queryByText("LP")).toBeNull();
  if (size === "large") expect(screen.getByText("ARAM · 31 min")).toBeTruthy();
  if (size === "wide") expect(screen.getByText("5 dernières parties")).toBeTruthy();
});

test("icons the source had not are asked again once the client is back", async () => {
  const send = vi.fn<(name: string, payload?: unknown) => Promise<unknown>>(() => Promise.resolve(null));
  const actions = { openWidgetSettings: () => undefined, mediaCommand: () => undefined, mediaArt: () => Promise.resolve(null), send };
  const ui = (view: LolView) => (
    <WidgetActionsContext.Provider value={actions}>
      <Lol size="large" data={{ view, queue: "solo" }} now={now} />
    </WidgetActionsContext.Provider>
  );
  const closed = profile({ live: false });
  const { rerender } = render(ui(closed));
  await act(async () => undefined);
  expect(screen.getAllByTestId("champion-initials").length).toBe(5);
  send.mockImplementation(() => Promise.resolve(IMG));
  rerender(ui({ ...closed, live: true, seenAt: now.getTime() }));
  await act(async () => undefined);
  expect(screen.queryAllByTestId("champion-initials").length).toBe(0);
  expect(screen.getByAltText("Ahri").getAttribute("src")).toBe(IMG);
});

test("a ranked queue without a game keeps its rank and an empty history", () => {
  show(profile({ solo: queue({ tier: "GOLD", division: "I", lp: 5, provisional: true }, recent(0, 0, []), []) }), "wide");
  expect(screen.getByText("Or I")).toBeTruthy();
  expect(screen.getByText("Aucune partie récente")).toBeTruthy();
  expect(document.body.textContent).not.toMatch(/NaN|%/);
});

test("an apex tier shows the tier alone, whatever its division", () => {
  show(profile({ solo: queue({ tier: "MASTER", division: "NA", lp: 210, provisional: false }) }), "small");
  expect(screen.getByText("Maître")).toBeTruthy();
  expect(screen.getByText("210")).toBeTruthy();
});

test("large lists five games, initials while the source has no image", async () => {
  const { container } = show(profile(), "large");
  await act(async () => undefined);
  expect(container.querySelectorAll("[data-game]").length).toBe(5);
  expect(container.querySelector("img")).toBeNull();
  expect(screen.getAllByTestId("champion-initials")[0]!.textContent).toBe("Ah");
  expect(screen.getAllByText("8 / 2 / 11").length).toBe(5);
  expect(screen.getAllByRole("img", { name: "Victoire" }).length).toBe(4);
  expect(screen.getAllByRole("img", { name: "Défaite" }).length).toBe(1);
});

test("large shows the images the source answers, with the champion's name as alt", async () => {
  const { container, send } = show(profile(), "large", "solo", IMG);
  await act(async () => undefined);
  const imgs = [...container.querySelectorAll("img")];
  expect(imgs.length).toBe(5 + 1);
  expect(screen.getByAltText("Ahri").getAttribute("src")).toBe(IMG);
  expect(screen.getByAltText("Platine")).toBeTruthy();
  expect(send).toHaveBeenCalledWith("image", { id: "champion:103" });
  expect(send).toHaveBeenCalledWith("image", { id: "emblem:PLATINUM" });
  expect(screen.queryAllByTestId("champion-initials").length).toBe(0);
});
