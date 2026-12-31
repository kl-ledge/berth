/** Runtime checks for the installed widgets of a snapshot. */

import { isNullableString, isRecord } from "./guardBasics";
import { isTileSize } from "./sizes";
import type { ExternalBarTone, ExternalSetting, ExternalWidget } from "./snapshot";

const isOption = (value: unknown) => isRecord(value) && typeof value.value === "string" && typeof value.label === "string";

const isOptional = (value: unknown, type: "string" | "number" | "boolean") => value === undefined || typeof value === type;

const isObject = (value: unknown) => isRecord(value) && !Array.isArray(value);

const isString = (value: unknown) => typeof value === "string";

const isAccess = (value: unknown) =>
  isRecord(value) && isNullableString(value.program) && Array.isArray(value.settings) && value.settings.every(isString);

const isProgram = (value: unknown) =>
  isRecord(value) &&
  (value.state === "stopped" ? isString(value.message) : ["idle", "starting", "running", "waiting"].some((state) => state === value.state));

const TONES: readonly unknown[] = ["normal", "soft", "accent", "success", "warning", "error"] satisfies ExternalBarTone[];

function isBarPart(value: unknown): boolean {
  if (!isRecord(value) || !TONES.includes(value.tone)) return false;
  if (isString(value.icon) || isString(value.badge)) return true;
  return isString(value.text) && typeof value.strong === "boolean" && typeof value.shrink === "boolean";
}

const isBarEntry = (value: unknown) =>
  isRecord(value) && isString(value.label) && isString(value.action) && isNullableString(value.icon) && typeof value.disabled === "boolean";

const isBarLine = (value: unknown) =>
  isRecord(value) &&
  Array.isArray(value.parts) &&
  value.parts.every(isBarPart) &&
  isNullableString(value.title) &&
  Array.isArray(value.menu) &&
  value.menu.every(isBarEntry);

function isBar(value: unknown): boolean {
  if (!isRecord(value) || !isString(value.hint) || !isRecord(value.state)) return false;
  const { kind, line } = value.state;
  const known = kind === "shown" ? isBarLine(line) : ["waiting", "hidden", "stopped"].some((other) => other === kind);
  return known && typeof value.flashes === "number" && typeof value.attempt === "number";
}

const isSizeRange = (value: unknown) => isRecord(value) && isTileSize(value.min) && isTileSize(value.max);

function isSetting(value: unknown): value is ExternalSetting {
  if (!isRecord(value) || typeof value.id !== "string" || typeof value.label !== "string" || typeof value.menu !== "boolean") return false;
  if (!isOptional(value.help, "string") || !(value.when === undefined || isObject(value.when))) return false;
  switch (value.type) {
    case "text":
    case "date":
      return typeof value.default === "string";
    case "number":
      return (
        typeof value.default === "number" &&
        isOptional(value.min, "number") &&
        isOptional(value.max, "number") &&
        isOptional(value.slider, "boolean") &&
        isOptional(value.step, "number") &&
        isOptional(value.unit, "string")
      );
    case "toggle":
      return typeof value.default === "boolean";
    case "choice":
      return typeof value.default === "string" && Array.isArray(value.options) && value.options.every(isOption);
    default:
      return false;
  }
}

/**
 * Checks one entry of the snapshot's `external` list.
 * @param value - Anything received from the Rust side.
 * @returns Whether `value` can be used as an installed widget.
 */
export function isExternalWidget(value: unknown): value is ExternalWidget {
  return (
    isRecord(value) &&
    typeof value.id === "string" &&
    typeof value.name === "string" &&
    typeof value.description === "string" &&
    isNullableString(value.version) &&
    isNullableString(value.author) &&
    isNullableString(value.icon) &&
    Array.isArray(value.sizes) &&
    value.sizes.every(isTileSize) &&
    (value.sizeRange === null || isSizeRange(value.sizeRange)) &&
    Array.isArray(value.settings) &&
    value.settings.every(isSetting) &&
    Array.isArray(value.hidden) &&
    value.hidden.every(isString) &&
    (value.access === null || isAccess(value.access)) &&
    typeof value.allowed === "boolean" &&
    (value.program === null || isProgram(value.program)) &&
    // Absent until Rust sends it.
    (value.bar === undefined || value.bar === null || isBar(value.bar)) &&
    isNullableString(value.note) &&
    isObject(value.values) &&
    isNullableString(value.error) &&
    typeof value.revision === "number"
  );
}
