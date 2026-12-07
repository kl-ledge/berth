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
  memUsed: 19.5 * GO,
  memTotal: 32 * GO,
  disk: { root: "C:", free: 43 * GO, total: 100 * GO },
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

test("small shows CPU, RAM and the drive with their percentages", () => {
  show(data());
  expect(screen.getByText("Système")).toBeTruthy();
  expect(screen.getByText("CPU")).toBeTruthy();
  expect(screen.getByText("34 %")).toBeTruthy();
  expect(screen.getByText("RAM")).toBeTruthy();
  expect(screen.getByText("61 %")).toBeTruthy();
  expect(screen.getByText("C:")).toBeTruthy();
  expect(screen.getByText("57 %")).toBeTruthy();
});

test("a drive at 91 % is amber, a drive at 57 % is blue", () => {
  const { unmount } = show(data({ disk: { root: "C:", free: 9 * GO, total: 100 * GO } }));
  expect(screen.getByRole("progressbar", { name: "C:" }).innerHTML).toContain("var(--warning)");
  unmount();
  show(data());
  expect(screen.getByRole("progressbar", { name: "C:" }).innerHTML).toContain("var(--info)");
});

test("before the second reading the CPU shows an ellipsis", () => {
  show(data({ cpu: null, cpuHistory: [] }));
  expect(screen.getByText("…")).toBeTruthy();
});

test("no data yet: the title and an ellipsis", () => {
  show(null);
  expect(screen.getByText("Système")).toBeTruthy();
  expect(screen.getByText("…")).toBeTruthy();
});

test("wide shows the CPU, its curve, the memory and the free space", () => {
  const { container } = show(data(), "wide");
  expect(screen.getByText("CPU 34 %")).toBeTruthy();
  expect(screen.getByText("RAM 19,5 / 32,0 Go")).toBeTruthy();
  expect(screen.getByText("C: 43,0 Go libres")).toBeTruthy();
  expect(container.querySelectorAll('svg[aria-hidden="true"]').length).toBe(1);
});

test("wide turns the free space amber from 90 % used", () => {
  show(data({ disk: { root: "C:", free: 5 * GO, total: 100 * GO } }), "wide");
  const line = screen.getByText("C: 5,0 Go libres");
  expect(line.getAttribute("style")).toContain("var(--warning)");
});
