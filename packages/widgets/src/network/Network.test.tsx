// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import type { WidgetSize } from "../snapshot";
import { Network } from "./Network";
import type { NetworkData } from "./parse";

const now = new Date(2026, 11, 7, 10, 0);

const data = (over: Partial<NetworkData> = {}): NetworkData => ({
  link: "wifi",
  name: "Maison",
  down: 12_400_000,
  up: 1_100_000,
  downHistory: [1, 5, 12_400_000],
  upHistory: [1, 2, 1_100_000],
  ...over,
});

function show(d: NetworkData | null, size: WidgetSize = "small") {
  return render(<Network size={size} data={d} now={now} />);
}

afterEach(cleanup);

test("small shows the name, both rates and the unit", () => {
  show(data());
  expect(screen.getByText("Maison")).toBeTruthy();
  expect(screen.getByText("↓ 12,4")).toBeTruthy();
  expect(screen.getByText("↑ 1,1")).toBeTruthy();
  expect(screen.getByText("Mo/s")).toBeTruthy();
});

test("without a name the link kind names the network", () => {
  const { unmount } = show(data({ name: null }));
  expect(screen.getByText("Wi-Fi")).toBeTruthy();
  unmount();
  const second = show(data({ name: null, link: "wired" }));
  expect(screen.getByText("Ethernet")).toBeTruthy();
  second.unmount();
  show(data({ name: null, link: "unknown" }));
  expect(screen.getByText("Réseau")).toBeTruthy();
});

test("offline says so and shows zero rates", () => {
  show(data({ link: "offline", name: "Maison" }));
  expect(screen.getByText("Hors ligne")).toBeTruthy();
  expect(screen.queryByText("Maison")).toBeNull();
  expect(screen.getByText("↓ 0,0")).toBeTruthy();
  expect(screen.getByText("↑ 0,0")).toBeTruthy();
});

test("no data yet: the title and an ellipsis", () => {
  show(null);
  expect(screen.getByText("Réseau")).toBeTruthy();
  expect(screen.getByText("…")).toBeTruthy();
});

test("wide shows two curves and both rates with their unit", () => {
  const { container } = show(data(), "wide");
  expect(container.querySelectorAll('svg[aria-hidden="true"]').length).toBe(2);
  expect(screen.getByText("↓ 12,4 Mo/s")).toBeTruthy();
  expect(screen.getByText("↑ 1,1 Mo/s")).toBeTruthy();
});

test("both curves share one scale, so a larger upload is not flattened", () => {
  const { container } = show(data({ downHistory: [1, 2, 3], upHistory: [10, 50, 100] }), "wide");
  const [down, up, ...rest] = [...container.querySelectorAll("polyline")];
  expect(rest).toHaveLength(0);
  if (!down || !up) throw new Error("two curves expected");
  expect(down.getAttribute("stroke")).toBe("var(--info)");
  expect(up.getAttribute("stroke")).toBe("var(--at-ink2)");
  const ys = (line: Element) =>
    line
      .getAttribute("points")!
      .split(" ")
      .map((p) => Number(p.split(",")[1]));
  expect(new Set(ys(up)).size).toBe(3);
  expect(Math.min(...ys(down))).toBeGreaterThan(Math.min(...ys(up)));
});
