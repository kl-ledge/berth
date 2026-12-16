// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { useRootMotion } from "./motion";
import type { Motion } from "./snapshot";

type Listener = () => void;

/** A controllable `prefers-reduced-motion: reduce` media query. */
function mockMedia(reduce: boolean) {
  const listeners = new Set<Listener>();
  const query = {
    matches: reduce,
    addEventListener: (_: string, l: Listener) => listeners.add(l),
    removeEventListener: (_: string, l: Listener) => listeners.delete(l),
  };
  const matchMedia = vi.fn(() => query);
  vi.stubGlobal("matchMedia", matchMedia);
  return {
    listeners,
    matchMedia,
    set(next: boolean) {
      query.matches = next;
      for (const l of [...listeners]) l();
    },
  };
}

function Root({ motion }: { motion: Motion | undefined }) {
  useRootMotion(motion);
  return null;
}

const motion = () => document.documentElement.dataset.motion;

beforeEach(() => {
  delete document.documentElement.dataset.motion;
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

test("Comme Windows is full while the system allows motion, reduced once it asks for less", () => {
  const media = mockMedia(false);
  render(<Root motion="system" />);
  expect(motion()).toBe("full");
  act(() => media.set(true));
  expect(motion()).toBe("reduced");
  act(() => media.set(false));
  expect(motion()).toBe("full");
});

test("before the first snapshot the window follows the system, as it always did", () => {
  mockMedia(true);
  render(<Root motion={undefined} />);
  expect(motion()).toBe("reduced");
});

test("Réduites and Aucune hold whatever the system says, and stop following it", () => {
  const media = mockMedia(false);
  const view = render(<Root motion="reduced" />);
  expect(motion()).toBe("reduced");
  expect(media.listeners.size).toBe(0);
  media.set(true);
  media.set(false);
  expect(motion()).toBe("reduced");
  view.rerender(<Root motion="none" />);
  expect(motion()).toBe("none");
  view.rerender(<Root motion="system" />);
  expect(motion()).toBe("full");
  expect(media.listeners.size).toBe(1);
  view.unmount();
  expect(media.listeners.size).toBe(0);
});
