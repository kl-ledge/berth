import { expect, test } from "vitest";
import { manifestFor, registry } from "./registry";

test("every registered manifest is found by its kind", () => {
  for (const manifest of registry) {
    expect(manifestFor(manifest.kind)).toBe(manifest);
  }
});

test("the clock is registered with its three sizes", () => {
  expect(manifestFor("clock")?.sizes).toEqual(["small", "wide", "large"]);
});

test("the calendar is registered with its three sizes", () => {
  expect(manifestFor("calendar")?.sizes).toEqual(["small", "wide", "large"]);
});

test("the weather is registered with its three sizes", () => {
  expect(manifestFor("weather")?.sizes).toEqual(["small", "wide", "large"]);
});

test("the music is registered with its three sizes and reads the snapshot's media", () => {
  const music = manifestFor("music");
  expect(music?.sizes).toEqual(["small", "wide", "large"]);
  const media = { title: "T", artist: "A", playing: true, positionMs: 0, durationMs: 1, artId: null };
  expect(music?.select({ media } as never)).toBe(media);
});
