import { expect, test } from "vitest";
import type { BatteryView } from "../../../lib/snapshot";
import { batteryNote } from "./battery";

const onBattery: BatteryView = { percent: 72, charging: false, filling: false, minutesLeft: 190 };

test("plugged in, the note says whether Windows charges", () => {
  expect(batteryNote({ ...onBattery, charging: true, filling: true, minutesLeft: null })).toEqual({ text: "En charge", low: false });
  expect(batteryNote({ ...onBattery, percent: 100, charging: true, minutesLeft: null })).toEqual({ text: "Branchée, chargée", low: false });
  expect(batteryNote({ ...onBattery, percent: 80, charging: true, minutesLeft: null })).toEqual({ text: "Branchée", low: false });
});

test("on battery, the note gives the time left when Windows knows it", () => {
  expect(batteryNote(onBattery).text).toBe("Sur batterie · environ 3 h 10");
  expect(batteryNote({ ...onBattery, minutesLeft: 125 }).text).toBe("Sur batterie · environ 2 h 05");
  expect(batteryNote({ ...onBattery, minutesLeft: 120 }).text).toBe("Sur batterie · environ 2 h");
  expect(batteryNote({ ...onBattery, minutesLeft: 45 }).text).toBe("Sur batterie · environ 45 min");
  expect(batteryNote({ ...onBattery, minutesLeft: 0 }).text).toBe("Sur batterie · moins de 5 min");
  expect(batteryNote({ ...onBattery, minutesLeft: null })).toEqual({ text: "Sur batterie", low: false });
});

test("under 20 % on battery, the note warns; plugged in, it does not", () => {
  expect(batteryNote({ ...onBattery, percent: 12, minutesLeft: 25 })).toEqual({ text: "Batterie faible · environ 25 min", low: true });
  expect(batteryNote({ ...onBattery, percent: 19, minutesLeft: null })).toEqual({ text: "Batterie faible", low: true });
  expect(batteryNote({ ...onBattery, percent: 20 }).low).toBe(false);
  expect(batteryNote({ ...onBattery, percent: 12, charging: true, filling: true, minutesLeft: null })).toEqual({ text: "En charge", low: false });
});
