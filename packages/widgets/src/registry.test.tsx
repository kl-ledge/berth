// @vitest-environment jsdom
import { render } from "@testing-library/react";
import { describe, expect, test } from "vitest";
import fixture from "../../../crates/berth-core/tests/fixtures/snapshot.json";
import { barManifests, manifestFor, registry } from "./registry";
import type { Snapshot } from "./snapshot";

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

describe.each(registry.map((manifest) => [manifest.kind, manifest] as const))("contract of %s", (_kind, manifest) => {
  test("has a valid identifier, unique in the registry", () => {
    expect(manifest.kind).toMatch(/^[a-z][a-z0-9-]{1,31}$/);
    expect(registry.filter((other) => other.kind === manifest.kind)).toHaveLength(1);
  });

  test("declares a non-empty, duplicate-free subset of the three sizes", () => {
    expect(manifest.sizes.length).toBeGreaterThan(0);
    expect(new Set(manifest.sizes).size).toBe(manifest.sizes.length);
    for (const size of manifest.sizes) expect(["small", "wide", "large"]).toContain(size);
  });

  test("renders in every declared size from the fixture's data", () => {
    const data = manifest.select(fixture as unknown as Snapshot);
    for (const size of manifest.sizes) {
      const view = render(<manifest.Component size={size} data={data} now={new Date(2026, 11, 7, 10, 0)} />);
      expect(view.container.firstChild).not.toBeNull();
      view.unmount();
    }
  });

  test("renders its bar view, when it has one and something to show, from the fixture's data", () => {
    if (!manifest.Bar) return;
    const data = manifest.select(fixture as unknown as Snapshot);
    // A widget with nothing to show (music without a session) is left out of the bar.
    if (manifest.barHidden?.(data)) return;
    const view = render(<manifest.Bar data={data} now={new Date(2026, 11, 7, 10, 0)} />);
    expect(view.container.firstChild).not.toBeNull();
    view.unmount();
  });
});

test("music, system, network and aircraft have a bar view", () => {
  expect(barManifests().map((manifest) => manifest.kind)).toEqual(["music", "system", "network", "aircraft"]);
});
