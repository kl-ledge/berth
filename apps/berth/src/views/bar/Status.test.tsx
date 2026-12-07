// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import type { StatusView } from "../../lib/snapshot";
import { Status, statusLabels } from "./Status";

afterEach(cleanup);

const wired: StatusView = { volume: { percent: 65, muted: false }, network: { kind: "wired" }, battery: null };

test("each status button is named after its Settings page and its readout", () => {
  expect(statusLabels(wired)).toEqual({ sound: "Son : volume 65 %", network: "Réseau : par câble", battery: null });
  expect(statusLabels({ ...wired, battery: { percent: 80, charging: false } }).battery).toBe("Batterie : 80 %");
  const muted = statusLabels({ ...wired, volume: { percent: 65, muted: true }, network: { kind: "wifi", bars: 3 } });
  expect([muted.sound, muted.network]).toEqual(["Son : volume coupé", "Réseau : Wi-Fi"]);
  expect(statusLabels({ ...wired, network: { kind: "offline" } }).network).toBe("Réseau : hors ligne");
  expect(statusLabels({ volume: null, network: { kind: "unknown" }, battery: null })).toEqual({ sound: null, network: "Réseau", battery: null });
});

test("no battery means no battery pictogram", () => {
  const { container, rerender } = render(<Status status={wired} />);
  expect(screen.getAllByRole("button").map((b) => b.getAttribute("aria-label"))).toEqual([
    "Son : volume 65 %",
    "Réseau : par câble",
  ]);
  expect(container.querySelectorAll("svg")).toHaveLength(2);
  expect(container.querySelector('[data-icon="battery"]')).toBeNull();
  rerender(<Status status={{ ...wired, battery: { percent: 80, charging: true } }} />);
  expect(container.querySelectorAll("svg")).toHaveLength(3);
  expect(container.querySelector('[data-icon="battery"]')).not.toBeNull();
});

test("each network state has its pictogram", () => {
  const { container, rerender } = render(<Status status={wired} />);
  expect(container.querySelector('[data-icon="wired"]')).not.toBeNull();
  rerender(<Status status={{ ...wired, network: { kind: "wifi", bars: 2 } }} />);
  expect(container.querySelector('[data-icon="wifi"]')).not.toBeNull();
  rerender(<Status status={{ ...wired, network: { kind: "offline" } }} />);
  expect(container.querySelector('[data-icon="offline"]')).not.toBeNull();
  rerender(<Status status={{ ...wired, volume: { percent: 0, muted: true } }} />);
  expect(container.querySelector('[data-icon="muted"]')).not.toBeNull();
});
