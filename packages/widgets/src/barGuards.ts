/**
 * Runtime check that a value received over IPC has the shape of the bar's
 * {@link BarView}.
 */

import { isNullableBoolean, isNullableString, isRecord } from "./guardBasics";
import type {
  ActiveApp,
  BarPanelView,
  BarView,
  BatteryView,
  Brightness,
  MonitorBrightness,
  NetworkView,
  OutputView,
  PanelTarget,
  StatusView,
  TrayIcon,
} from "./snapshot";

function isTrayIcon(value: unknown): value is TrayIcon {
  return isRecord(value) && typeof value.key === "string" && typeof value.tip === "string" && isNullableString(value.imageId);
}

function isNetwork(value: unknown): value is NetworkView {
  if (!isRecord(value)) return false;
  switch (value.kind) {
    case "wired":
    case "offline":
    case "unknown":
      return true;
    case "wifi":
      return typeof value.bars === "number";
    default:
      return false;
  }
}

function isStatus(value: unknown): value is StatusView {
  return (
    isRecord(value) &&
    (value.volume === null || (isRecord(value.volume) && typeof value.volume.percent === "number" && typeof value.volume.muted === "boolean")) &&
    isNetwork(value.network) &&
    (value.battery === null || isBattery(value.battery)) &&
    Array.isArray(value.outputs) &&
    value.outputs.every(isOutput) &&
    (value.bluetooth === "absent" || value.bluetooth === "on" || value.bluetooth === "off") &&
    isNullableBoolean(value.darkMode) &&
    isNullableBoolean(value.dnd)
  );
}

function isBattery(value: unknown): value is BatteryView {
  return (
    isRecord(value) &&
    typeof value.percent === "number" &&
    typeof value.charging === "boolean" &&
    typeof value.filling === "boolean" &&
    (value.minutesLeft === null || typeof value.minutesLeft === "number")
  );
}

function isOutput(value: unknown): value is OutputView {
  return isRecord(value) && typeof value.id === "string" && typeof value.name === "string" && typeof value.current === "boolean";
}

function isBrightness(value: unknown): value is Brightness {
  if (!isRecord(value)) return false;
  switch (value.kind) {
    case "reading":
    case "unsupported":
      return true;
    case "level":
      return typeof value.percent === "number";
    default:
      return false;
  }
}

function isMonitorBrightness(value: unknown): value is MonitorBrightness {
  return isRecord(value) && typeof value.monitor === "string" && isBrightness(value.brightness);
}

const PANEL_KINDS: ReadonlySet<string> = new Set(["berthMenu", "windowMenu", "help", "tray", "control", "clock", "barEdit"]);

function isPanelTarget(value: unknown): value is PanelTarget {
  if (!isRecord(value) || typeof value.kind !== "string") return false;
  if (value.kind === "appMenu") return typeof value.index === "number";
  if (value.kind === "barWidget") return typeof value.widget === "string";
  return PANEL_KINDS.has(value.kind);
}

function isBarPanel(value: unknown): value is BarPanelView {
  return isRecord(value) && typeof value.monitor === "string" && isPanelTarget(value.target);
}

function isActiveApp(value: unknown): value is ActiveApp {
  return isRecord(value) && typeof value.name === "string" && isNullableString(value.iconId) && typeof value.startMenu === "boolean";
}

/**
 * Whether `value` has the shape of a {@link BarView}.
 * @param value - Anything received over IPC.
 * @returns `true` when `value` is a bar view.
 */
export function isBar(value: unknown): value is BarView {
  return (
    isRecord(value) &&
    (value.app === null || isActiveApp(value.app)) &&
    isRecord(value.tray) &&
    Array.isArray(value.tray.pinned) &&
    value.tray.pinned.every(isTrayIcon) &&
    Array.isArray(value.tray.hidden) &&
    value.tray.hidden.every(isTrayIcon) &&
    isStatus(value.status) &&
    Array.isArray(value.brightness) &&
    value.brightness.every(isMonitorBrightness) &&
    (value.panel === null || isBarPanel(value.panel))
  );
}
