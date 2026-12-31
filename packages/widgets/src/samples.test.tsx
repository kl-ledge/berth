// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, test, vi } from "vitest";
import { WidgetActionsContext, type WidgetActions } from "./actions";
import type { LolData } from "./lol/manifest";
import { parseLol } from "./lol/parse";
import { mercedesSample } from "./mercedes/sample";
import { SAMPLE_COVER } from "./music/sample";
import { registry } from "./registry";
import { weatherSample } from "./weather/sample";

/** Sunday 6 December 2026, 14:32: the clock of the mockups. */
const NOW = new Date(2026, 11, 6, 14, 32);
/** What a tile says when it has nothing to show: a notice, a sign-in, « … » before the first value. */
const EMPTY =
  /absent|installé|ne répond pas|pas de réponse|se connecter|pas connecté|reconnecte|en attente…|indisponible|injoignable|hors ligne|aucun|non réglée|choisir une ville|ouvrir le client|dégagé|…/i;

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe.each(registry.map((manifest) => [manifest.kind, manifest] as const))("sample of %s", (_kind, manifest) => {
  const sample = (now: Date) => {
    if (!manifest.sample) throw new Error("no sample");
    return manifest.sample(now);
  };

  test.each(manifest.sizes)("fills the %s tile and asks for nothing but images", async (size) => {
    const errors = vi.spyOn(console, "error");
    const send = vi.fn<WidgetActions["send"]>(() => Promise.resolve(null));
    const other = vi.fn();
    const actions: WidgetActions = {
      openWidgetSettings: other,
      mediaCommand: other,
      mediaArt: (id) => {
        if (id !== SAMPLE_COVER.id) other(id);
        return Promise.resolve(null);
      },
      send,
    };
    const view = render(
      <WidgetActionsContext.Provider value={actions}>
        <manifest.Component size={size} data={sample(NOW)} now={NOW} />
      </WidgetActionsContext.Provider>,
    );
    // Lets the images' answers land.
    await act(async () => {});
    expect(view.container.firstChild).not.toBeNull();
    expect(view.container.textContent).not.toMatch(EMPTY);
    expect(other).not.toHaveBeenCalled();
    expect(send.mock.calls.filter(([name]) => name !== "image")).toEqual([]);
    expect(errors).not.toHaveBeenCalled();
  });

  test("has the shape its source publishes", () => {
    const data = sample(NOW);
    expect(manifest.parse ? manifest.parse(data) : data).toEqual(data);
  });

  test("is the same for the same time", () => {
    expect(sample(new Date(NOW))).toEqual(sample(NOW));
  });
});

test.each(["small", "wide", "large"] as const)("the music sample shows its cover once answered in the %s tile", async (size) => {
  const music = registry.find((manifest) => manifest.kind === "music")!;
  const actions: WidgetActions = {
    openWidgetSettings: () => undefined,
    mediaCommand: () => undefined,
    mediaArt: (id) => Promise.resolve(id === SAMPLE_COVER.id ? SAMPLE_COVER.url : null),
    send: () => Promise.resolve(null),
  };
  const { container } = render(
    <WidgetActionsContext.Provider value={actions}>
      <music.Component size={size} data={music.sample?.(NOW)} now={NOW} />
    </WidgetActionsContext.Provider>,
  );
  await act(async () => {});
  expect(container.querySelector("img")?.getAttribute("src")).toBe(SAMPLE_COVER.url);
});

test("the League sample's view has the shape its source publishes", () => {
  const { view } = registry.find((manifest) => manifest.kind === "lol")?.sample?.(NOW) as LolData;
  expect(view).not.toBeNull();
  expect(parseLol(view)).toEqual(view);
});

test("the weather's five days follow today", () => {
  const weekdays = (now: Date) => {
    const view = weatherSample(now);
    return view.state === "ready" ? view.forecast.days.map((day) => day.weekday) : [];
  };
  expect(weekdays(NOW)).toEqual([0, 1, 2, 3, 4]);
  expect(weekdays(new Date(2026, 11, 9, 10, 0))).toEqual([3, 4, 5, 6, 0]);
});

test("the car's charge ends tomorrow when it passes midnight", () => {
  expect(mercedesSample(NOW)).toMatchObject({ endTime: "15:52", endDay: false });
  expect(mercedesSample(new Date(2026, 11, 6, 23, 30))).toMatchObject({ endTime: "00:50", endDay: true });
});
