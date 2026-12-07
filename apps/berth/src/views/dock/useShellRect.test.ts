import { expect, test } from "vitest";
import type { ShellRect } from "../../lib/ipc";
import { shellReporter } from "./useShellRect";

test("the shell reports its rect once per frame and only on change", () => {
  const frames: (() => void)[] = [];
  const nextFrame = () => frames.splice(0).forEach((run) => run());
  let rect: ShellRect = { x: 35, y: 0, width: 173, height: 58, viewHeight: 68 };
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
  expect(reported).toEqual([{ x: 35, y: 0, width: 173, height: 58, viewHeight: 68 }, rect]);
});

test("each report carries the time of its measure, so that Rust can drop one that comes late", () => {
  const frames: (() => void)[] = [];
  const nextFrame = () => frames.splice(0).forEach((run) => run());
  let rect: ShellRect = { x: 35, y: 0, width: 173, height: 58, viewHeight: 68 };
  let clock = 1000;
  const times: number[] = [];
  const schedule = shellReporter(
    () => rect,
    (_sent, at) => times.push(at),
    (run) => frames.push(run),
    () => clock,
  );

  schedule();
  nextFrame();
  clock = 1016;
  rect = { ...rect, width: 190 };
  schedule();
  nextFrame();
  expect(times).toEqual([1000, 1016]);
});
