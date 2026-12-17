import { expect, test } from "vitest";
import type { StatusView } from "../../../lib/snapshot";
import { bluetoothLabel, dndLabel, networkLabel, statusButtonLabel } from "./labels";

const wired: StatusView = {
  volume: { percent: 65, muted: false },
  network: { kind: "wired" },
  battery: null,
  outputs: [],
  bluetooth: "on",
  darkMode: false,
  dnd: false,
};

test("each network state has its French label", () => {
  expect(networkLabel({ kind: "wired" })).toBe("Par câble");
  expect(networkLabel({ kind: "wifi", bars: 3 })).toBe("Wi-Fi");
  expect(networkLabel({ kind: "offline" })).toBe("Hors ligne");
  expect(networkLabel({ kind: "unknown" })).toBe("Inconnu");
});

test("each Bluetooth state has its French label", () => {
  expect(bluetoothLabel("on")).toBe("Activé");
  expect(bluetoothLabel("off")).toBe("Désactivé");
  expect(bluetoothLabel("absent")).toBe("Indisponible");
});

test("the status button says what its pictograms show", () => {
  expect(statusButtonLabel(wired)).toBe("Centre de contrôle : volume 65 %, réseau par câble");
  expect(
    statusButtonLabel({
      ...wired,
      volume: { percent: 65, muted: true },
      network: { kind: "wifi", bars: 2 },
      battery: { percent: 80, charging: false, filling: false, minutesLeft: null },
    }),
  ).toBe("Centre de contrôle : volume coupé, réseau Wi-Fi, batterie 80 %");
  expect(statusButtonLabel({ ...wired, battery: { percent: 80, charging: true, filling: true, minutesLeft: null } })).toBe(
    "Centre de contrôle : volume 65 %, réseau par câble, batterie 80 %, branchée",
  );
  expect(statusButtonLabel({ ...wired, volume: null, network: { kind: "offline" } })).toBe("Centre de contrôle : réseau hors ligne");
});

test("each do-not-disturb state has its French label", () => {
  expect([dndLabel(true), dndLabel(false), dndLabel(null)]).toEqual(["Activé", "Désactivé", "Inconnu"]);
});
