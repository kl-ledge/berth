// @vitest-environment jsdom
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import type { StatusTipContent } from "../../lib/ipc";
import type { StatusView } from "../../lib/snapshot";

type Handler = (event: { payload: unknown }) => void;
const handlers = new Map<string, Handler>();
const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, h: Handler) => {
    handlers.set(name, h);
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("@tauri-apps/api/webviewWindow", () => ({
  getCurrentWebviewWindow: () => ({ listen: () => Promise.resolve(() => undefined) }),
}));

import { StatusTipWindow } from "./StatusTipWindow";

const STATUS: StatusView = {
  volume: null,
  network: { kind: "wifi", bars: 3 },
  battery: { percent: 15, charging: false, filling: false, minutesLeft: null },
  outputs: [],
  bluetooth: "absent",
  darkMode: null,
  dnd: null,
};

const NETWORK = { link: "wifi", name: "Maison-5G", down: 12_400_000, up: 310_000, downHistory: [], upHistory: [] };

/** A snapshot of the fixture with `status` on the bar and `widgets` published. */
const snapshot = (status: StatusView = STATUS, widgets: Record<string, unknown> = {}) => ({
  ...fixture,
  bar: { ...fixture.bar, status },
  widgets,
});

let pending: StatusTipContent | null;
let first: ReturnType<typeof snapshot>;
/** What the card measures, in CSS pixels, before any transform. */
let size = { width: 120, height: 42 };

beforeEach(() => {
  handlers.clear();
  pending = { opening: 3, item: "battery" };
  first = snapshot();
  size = { width: 120, height: 42 };
  const computed = window.getComputedStyle.bind(window);
  vi.spyOn(window, "getComputedStyle").mockImplementation((element, pseudo) =>
    element.classList.contains("berth-status-tip")
      ? ({ width: `${size.width}px`, height: `${size.height}px` } as CSSStyleDeclaration)
      : computed(element, pseudo),
  );
  invoke.mockReset();
  invoke.mockImplementation((name: string) => {
    if (name === "get_snapshot") return Promise.resolve(first);
    if (name === "popup_glass") return Promise.resolve(false);
    if (name === "status_tip_content") return Promise.resolve(pending);
    return Promise.resolve(undefined);
  });
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const readies = () => invoke.mock.calls.filter((call) => call[0] === "status_tip_ready").map((call) => call[1] as Record<string, unknown>);
const settle = () => new Promise((resolve) => setTimeout(resolve, 20));

test("the battery bubble gives the charge and warns of a low one, then says it is drawn", async () => {
  render(<StatusTipWindow />);
  const tip = await screen.findByRole("tooltip");
  expect(tip.textContent).toContain("Batterie 15 %");
  const low = tip.querySelector('[data-low="true"]');
  expect(low?.textContent).toBe("Batterie faible");
  await waitFor(() => expect(readies()).toHaveLength(1));
  expect(readies()[0]).toEqual({ opening: 3, card: { width: 120, height: 42 } });
  await settle();
  expect(readies()).toHaveLength(1);
});

test("the same opening sent again says nothing more", async () => {
  render(<StatusTipWindow />);
  await waitFor(() => expect(readies()).toHaveLength(1));
  act(() => handlers.get("berth://status-tip")?.({ payload: { opening: 3, item: "battery" } }));
  await settle();
  expect(readies()).toHaveLength(1);
});

test("the network bubble waits for the rates, and a card that grows is placed again", async () => {
  pending = { opening: 3, item: "network" };
  render(<StatusTipWindow />);
  const tip = await screen.findByRole("tooltip");
  expect(tip.textContent).toContain("Wi-Fi");
  expect(tip.textContent).toContain("…");
  await waitFor(() => expect(readies()).toHaveLength(1));

  size = { width: 180, height: 42 };
  act(() => handlers.get("berth://snapshot")?.({ payload: snapshot(STATUS, { network: NETWORK }) }));
  await waitFor(() => expect(tip.textContent).toContain("↓ 12,4 Mo/s"));
  expect(tip.textContent).toContain("Wi-Fi · Maison-5G");
  expect(tip.textContent).toContain("↑ 310,0 Ko/s");
  await waitFor(() => expect(readies()).toHaveLength(2));
  expect(readies()[1]).toEqual({ opening: 3, card: { width: 180, height: 42 } });

  act(() => handlers.get("berth://snapshot")?.({ payload: snapshot(STATUS, { network: { ...NETWORK, down: 12_500_000 } }) }));
  await waitFor(() => expect(tip.textContent).toContain("↓ 12,5 Mo/s"));
  await settle();
  expect(readies()).toHaveLength(2);
});

test("a fractional card is reported whole, rounded up", async () => {
  size = { width: 120.4, height: 41.5 };
  render(<StatusTipWindow />);
  await waitFor(() => expect(readies()).toHaveLength(1));
  expect(readies()[0]).toEqual({ opening: 3, card: { width: 121, height: 42 } });
});

test("a pictogram without hardware draws nothing and says nothing", async () => {
  pending = { opening: 4, item: "volume" };
  const { container } = render(<StatusTipWindow />);
  await waitFor(() => expect(invoke).toHaveBeenCalledWith("status_tip_content"));
  await settle();
  expect(container.childElementCount).toBe(0);
  expect(readies()).toEqual([]);
});
