import { expect, test } from "vitest";
import type { ReportStamp, ShellRect } from "../../lib/ipc";
import { shellReporter, watchRatio } from "./useShellRect";

test("the shell reports its rect once per frame and only on change", () => {
  const frames: (() => void)[] = [];
  const nextFrame = () => frames.splice(0).forEach((run) => run());
  let rect: ShellRect = { x: 35, y: 0, width: 173, height: 58, viewHeight: 68, ratio: 1 };
  const reported: ShellRect[] = [];
  let measures = 0;
  const schedule = shellReporter(
    () => {
      measures += 1;
      return rect;
    },
    (sent) => reported.push(sent),
    (run) => frames.push(run),
  );

  schedule();
  schedule();
  schedule();
  nextFrame();
  expect(measures).toBe(1);
  expect(reported).toEqual([rect]);

  schedule();
  nextFrame();
  expect(reported).toHaveLength(1);

  rect = { ...rect, x: 20, width: 203 };
  schedule();
  schedule();
  nextFrame();
  expect(reported).toEqual([{ x: 35, y: 0, width: 173, height: 58, viewHeight: 68, ratio: 1 }, rect]);
});

test("a change of the view's scale alone is reported: Rust maps the shell with it", () => {
  const frames: (() => void)[] = [];
  const nextFrame = () => frames.splice(0).forEach((run) => run());
  let rect: ShellRect = { x: 35, y: 0, width: 173, height: 58, viewHeight: 68, ratio: 1 };
  const reported: ShellRect[] = [];
  const schedule = shellReporter(
    () => rect,
    (sent) => reported.push(sent),
    (run) => frames.push(run),
  );

  schedule();
  nextFrame();
  rect = { ...rect, ratio: 1.25 };
  schedule();
  nextFrame();
  expect(reported).toEqual([{ ...rect, ratio: 1 }, rect]);
});

test("each report carries its document's session and a count that only grows", () => {
  const frames: (() => void)[] = [];
  const nextFrame = () => frames.splice(0).forEach((run) => run());
  let rect: ShellRect = { x: 35, y: 0, width: 173, height: 58, viewHeight: 68, ratio: 1 };
  const stamps: ReportStamp[] = [];
  const first = shellReporter(
    () => rect,
    (_sent, stamp) => stamps.push(stamp),
    (run) => frames.push(run),
  );
  // A second reporter in the same document, as after the shell element changes.
  const second = shellReporter(
    () => rect,
    (_sent, stamp) => stamps.push(stamp),
    (run) => frames.push(run),
  );

  first();
  nextFrame();
  rect = { ...rect, width: 190 };
  first();
  second();
  nextFrame();
  expect(stamps).toHaveLength(3);
  const [a, b, c] = stamps;
  expect(a?.session).toMatch(/^[0-9a-f-]{36}$/);
  expect(new Set(stamps.map((stamp) => stamp.session)).size).toBe(1);
  expect(a && b && c && a.seq < b.seq && b.seq < c.seq).toBe(true);
});

test("a change of devicePixelRatio alone asks for a report, at each new ratio", () => {
  const queries: { media: string; fire: () => void; removed: boolean }[] = [];
  const view = {
    devicePixelRatio: 1,
    matchMedia: (media: string) => {
      const entry = { media, fire: () => {}, removed: false };
      queries.push(entry);
      return {
        media,
        addEventListener: (_: string, listener: () => void) => {
          entry.fire = listener;
        },
        removeEventListener: () => {
          entry.removed = true;
        },
      } as unknown as MediaQueryList;
    },
  };
  let calls = 0;
  const stop = watchRatio(() => (calls += 1), view);
  expect(queries.map((q) => q.media)).toEqual(["(resolution: 1dppx)"]);
  view.devicePixelRatio = 1.25;
  queries[0]?.fire();
  expect(calls).toBe(1);
  expect(queries.map((q) => q.media)).toEqual(["(resolution: 1dppx)", "(resolution: 1.25dppx)"]);
  stop();
  expect(queries[1]?.removed).toBe(true);
});
