import { expect, test } from "vitest";
import fixture from "../../../crates/berth-core/tests/fixtures/snapshot.json";
import { manifestFor } from "./registry";
import type { MediaState, Place, Snapshot } from "./snapshot";

const base = fixture as unknown as Snapshot;
const brussels: Place = {
  name: "Bruxelles",
  region: "Région de Bruxelles-Capitale, Belgique",
  latitude: 50.85,
  longitude: 4.35,
};
const media = (playing: boolean): MediaState => ({
  title: "T",
  artist: "A",
  playing,
  positionMs: 0,
  durationMs: 1,
  artId: null,
});
const withSettings = (settings: Partial<Snapshot["settings"]>): Snapshot => ({
  ...base,
  settings: { ...base.settings, ...settings },
});
const manifest = (kind: string) => {
  const found = manifestFor(kind);
  if (!found) throw new Error(`no ${kind}`);
  return found;
};

test("the weather line and entry name the city", () => {
  const weather = manifest("weather");
  const snapshot = withSettings({ place: brussels });
  expect(weather.source(snapshot)).toBe("Bruxelles · Open-Meteo");
  expect(weather.menu?.(snapshot)).toEqual([
    { type: "action", label: "Changer de ville…", hint: "Bruxelles", run: { intent: "openSettings", page: "weather" } },
  ]);
  const none = withSettings({ place: null });
  expect(weather.source(none)).toBe("Open-Meteo");
  const entry = weather.menu?.(none)?.[0];
  expect(entry?.type === "action" && entry.hint).toBeFalsy();
});

test("the music entries follow the player", () => {
  const music = manifest("music");
  const playing = music.menu?.({ ...base, media: media(true) }) ?? [];
  expect(playing.map((entry) => entry.label)).toEqual(["Pause", "Piste suivante", "Piste précédente"]);
  expect(playing.map((entry) => (entry.type === "action" ? entry.run : null))).toEqual([
    { intent: "mediaCommand", action: "playPause" },
    { intent: "mediaCommand", action: "next" },
    { intent: "mediaCommand", action: "previous" },
  ]);
  expect(music.menu?.({ ...base, media: media(false) })?.[0]?.label).toBe("Lecture");
  const idle = music.menu?.({ ...base, media: null }) ?? [];
  expect(idle).toHaveLength(3);
  for (const entry of idle) expect(entry.type === "action" && entry.disabled).toBe(true);
});

test("the aircraft line says where and how far", () => {
  const aircraft = manifest("aircraft");
  const aircraftSettings = (followWeather: boolean) => ({
    ...base.settings.aircraft,
    followWeather,
    radiusKm: 10,
  });
  const follow = withSettings({ place: brussels, aircraft: aircraftSettings(true) });
  expect(aircraft.source(follow)).toBe("Bruxelles · 10 km");
  expect(aircraft.source(withSettings({ place: null, aircraft: aircraftSettings(true) }))).toBe("10 km");
  const home = withSettings({ place: brussels, aircraft: aircraftSettings(false) });
  expect(aircraft.source(home)).toBe("Maison · 10 km");
  expect(aircraft.menu?.(home)).toEqual([
    {
      type: "action",
      label: "Régler le lieu et le rayon…",
      hint: "10 km",
      run: { intent: "openSettings", page: "aircraft" },
    },
  ]);
});

test("the League entry is a Solo/Flex choice on the queue", () => {
  const snapshot = withSettings({ lol: { ...base.settings.lol, queue: "flex" } });
  expect(manifest("lol").menu?.(snapshot)).toEqual([
    {
      type: "choice",
      label: "File",
      value: "flex",
      options: [
        { value: "solo", label: "Solo", run: { intent: "setLolQueue", queue: "solo" } },
        { value: "flex", label: "Flex", run: { intent: "setLolQueue", queue: "flex" } },
      ],
    },
  ]);
});

test("clock, calendar, system and network declare no entries", () => {
  for (const kind of ["clock", "calendar", "system", "network"]) expect(manifest(kind).menu).toBeUndefined();
});
