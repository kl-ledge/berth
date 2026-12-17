import { expect, test } from "vitest";
import type { NetworkData } from "@berth/widgets";
import type { StatusView } from "../../../lib/snapshot";
import { tipLines } from "./tip";

const status: StatusView = {
  volume: { percent: 30, muted: false },
  network: { kind: "wired" },
  battery: { percent: 72, charging: false, filling: false, minutesLeft: 190 },
  outputs: [
    { id: "a", name: "Speakers", current: false },
    { id: "b", name: "Headphones (GCH Bose)", current: true },
  ],
  bluetooth: "on",
  darkMode: null,
  dnd: null,
};

const data: NetworkData = { link: "wifi", name: "Maison-5G", down: 12_400_000, up: 310_000, downHistory: [], upHistory: [] };

test("volume: percent, muted, current output, absent", () => {
  expect(tipLines("volume", status, null)).toEqual({ title: "Volume 30 %", detail: "Headphones (GCH Bose)", rates: null, low: false });
  expect(tipLines("volume", { ...status, volume: { percent: 30, muted: true } }, null)?.title).toBe("Son coupé");
  expect(tipLines("volume", { ...status, outputs: [] }, null)?.detail).toBeNull();
  expect(tipLines("volume", { ...status, volume: null }, null)).toBeNull();
});

test("Wi-Fi: name and rates, pending, unnamed", () => {
  const wifi: StatusView = { ...status, network: { kind: "wifi", bars: 3 } };
  expect(tipLines("network", wifi, data)).toEqual({
    title: "Wi-Fi · Maison-5G",
    detail: null,
    rates: { down: "↓ 12,4 Mo/s", up: "↑ 310,0 Ko/s" },
    low: false,
  });
  expect(tipLines("network", wifi, null)).toEqual({ title: "Wi-Fi", detail: "…", rates: null, low: false });
  expect(tipLines("network", wifi, { ...data, name: null })?.title).toBe("Wi-Fi");
});

test("wired, unknown and offline", () => {
  expect(tipLines("network", status, { ...data, link: "wired", name: "Réseau 2" })?.title).toBe("Réseau 2");
  expect(tipLines("network", status, { ...data, link: "wired", name: null })?.title).toBe("Par câble");
  const unknown: StatusView = { ...status, network: { kind: "unknown" } };
  expect(tipLines("network", unknown, data)).toMatchObject({ title: "Réseau inconnu", rates: { down: "↓ 12,4 Mo/s" } });
  expect(tipLines("network", { ...status, network: { kind: "offline" } }, data)).toEqual({
    title: "Hors ligne",
    detail: "Aucune connexion",
    rates: null,
    low: false,
  });
});

test("battery: line, low, absent", () => {
  expect(tipLines("battery", status, null)).toEqual({ title: "Batterie 72 %", detail: "Sur batterie · environ 3 h 10", rates: null, low: false });
  const low = { ...status, battery: { percent: 15, charging: false, filling: false, minutesLeft: 30 } };
  expect(tipLines("battery", low, null)?.low).toBe(true);
  expect(tipLines("battery", { ...status, battery: null }, null)).toBeNull();
});
