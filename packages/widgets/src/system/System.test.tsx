// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import type { WidgetSize } from "../snapshot";
import { System, isHot } from "./System";
import type { SystemData } from "./parse";

const now = new Date(2026, 11, 7, 10, 0);
const GO = 1_000_000_000;

const data = (over: Partial<SystemData> = {}): SystemData => ({
  cpu: 34,
  cpuHistory: [10, 20, 34],
  gpu: 18,
  gpuHistory: [8, 12, 18],
  memUsed: 19.5 * GO,
  memTotal: 32 * GO,
  disks: [
    { root: "C:", free: 43 * GO, total: 100 * GO },
    { root: "D:", free: 800 * GO, total: 1000 * GO },
  ],
  ...over,
});

function show(d: SystemData | null, size: WidgetSize = "small") {
  return render(<System size={size} data={d} now={now} />);
}

afterEach(cleanup);

test("isHot from 90 %", () => {
  expect(isHot(89, 100)).toBe(false);
  expect(isHot(90, 100)).toBe(true);
  expect(isHot(0, 0)).toBe(false);
});

test("small shows CPU, GPU, RAM and both drives with their percentages", () => {
  show(data());
  expect(screen.getByText("Système")).toBeTruthy();
  expect(screen.getByText("CPU")).toBeTruthy();
  expect(screen.getByText("34 %")).toBeTruthy();
  expect(screen.getByText("GPU")).toBeTruthy();
  expect(screen.getByText("18 %")).toBeTruthy();
  expect(screen.getByText("RAM")).toBeTruthy();
  expect(screen.getByText("61 %")).toBeTruthy();
  expect(screen.getByText("C:")).toBeTruthy();
  expect(screen.getByText("57 %")).toBeTruthy();
  expect(screen.getByText("D:")).toBeTruthy();
  expect(screen.getByText("20 %")).toBeTruthy();
  expect(screen.getAllByRole("progressbar")).toHaveLength(5);
});

test("the bars are thin: 3 px", () => {
  show(data());
  for (const bar of screen.getAllByRole("progressbar")) expect(bar.style.height).toBe("3px");
});

test("without a D: drive, only the system drive shows", () => {
  show(data({ disks: [{ root: "C:", free: 43 * GO, total: 100 * GO }] }));
  expect(screen.queryByText("D:")).toBeNull();
  expect(screen.getAllByRole("progressbar")).toHaveLength(4);
});

test("a drive at 91 % is amber, a drive at 57 % is blue", () => {
  const { unmount } = show(data({ disks: [{ root: "C:", free: 9 * GO, total: 100 * GO }] }));
  expect(screen.getByRole("progressbar", { name: "C:" }).innerHTML).toContain("var(--warning)");
  unmount();
  show(data());
  expect(screen.getByRole("progressbar", { name: "C:" }).innerHTML).toContain("var(--info)");
});

test("before the second reading the CPU or GPU shows an ellipsis", () => {
  const { unmount } = show(data({ cpu: null, cpuHistory: [] }));
  expect(screen.getByText("…")).toBeTruthy();
  unmount();
  show(data({ gpu: null, gpuHistory: [] }));
  expect(screen.getByText("…")).toBeTruthy();
});

test("no data yet: the title and an ellipsis", () => {
  show(null);
  expect(screen.getByText("Système")).toBeTruthy();
  expect(screen.getByText("…")).toBeTruthy();
});

test("wide shows CPU, GPU, both curves, the memory and the free space", () => {
  const { container } = show(data(), "wide");
  expect(screen.getByText("CPU 34 %")).toBeTruthy();
  expect(screen.getByText("GPU 18 %")).toBeTruthy();
  expect(screen.getByText("RAM 19,5 / 32,0 Go")).toBeTruthy();
  expect(screen.getByText("C: 43,0 Go libres")).toBeTruthy();
  expect(screen.getByText("D: 800,0 Go libres")).toBeTruthy();
  expect(container.querySelectorAll('svg[aria-hidden="true"]').length).toBe(2);
  const [cpuLine, gpuLine, ...rest] = [...container.querySelectorAll("polyline")];
  expect(rest).toHaveLength(0);
  expect(cpuLine?.getAttribute("stroke")).toBe("var(--info)");
  expect(gpuLine?.getAttribute("stroke")).toBe("var(--at-coral)");
});

test("wide turns the free space amber from 90 % used", () => {
  show(data({ disks: [{ root: "C:", free: 5 * GO, total: 100 * GO }] }), "wide");
  const line = screen.getByText("C: 5,0 Go libres");
  expect(line.getAttribute("style")).toContain("var(--warning)");
});

test("each usage bar is marked as a track, for its edge without a background", () => {
  show(data());
  for (const bar of screen.getAllByRole("progressbar")) expect(bar.classList.contains("berth-track")).toBe(true);
});
