// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, expect, test } from "vitest";
import { usePixelSnap } from "./usePixelSnap";

function setRatio(ratio: number) {
  Object.defineProperty(window, "devicePixelRatio", { configurable: true, value: ratio });
}

/** Renders a box laid out at `left`, `top` and returns every shift the hook applied. */
function shifts(left: number, top: number): number[][] {
  const applied: number[][] = [];
  function Box() {
    const ref = useRef<HTMLSpanElement>(null);
    usePixelSnap(ref, (x, y) => applied.push([x, y]));
    return <span ref={ref} />;
  }
  const proto = HTMLElement.prototype;
  const original = proto.getBoundingClientRect;
  proto.getBoundingClientRect = () => ({ x: left, y: top, left, top, width: 12, height: 12, right: left + 12, bottom: top + 12, toJSON: () => ({}) });
  try {
    render(<Box />);
  } finally {
    proto.getBoundingClientRect = original;
  }
  return applied;
}

afterEach(() => {
  cleanup();
  setRatio(1);
});

test("moves the content onto the next device pixel, after measuring it unmoved", () => {
  setRatio(1.25);
  const applied = shifts(128.75, 6.875);
  expect(applied[0]).toEqual([0, 0]);
  const [x, y] = applied.at(-1) ?? [];
  expect(x).toBeCloseTo(0.75, 9);
  expect(y).toBeCloseTo(0.25, 9);
});

test("does not move content that already starts on a device pixel", () => {
  setRatio(1);
  expect(shifts(128.75, 6.875).at(-1)).toEqual([0, 0]);
});
