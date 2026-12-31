/** Runtime checks for the installed widgets of a snapshot. */

import { isNullableString, isRecord } from "./guardBasics";
import { isTileSize } from "./sizes";
import type { AccountField, ExternalLive, ExternalSetting, ExternalWidget, Tone } from "./snapshot";

const isOption = (value: unknown) => isRecord(value) && typeof value.value === "string" && typeof value.label === "string";

const isOptional = (value: unknown, type: "string" | "number" | "boolean") => value === undefined || typeof value === type;

const isObject = (value: unknown) => isRecord(value) && !Array.isArray(value);

const isString = (value: unknown) => typeof value === "string";

const isOptions = (value: unknown) => Array.isArray(value) && value.every(isOption);

const TONES: readonly unknown[] = ["normal", "soft", "accent", "success", "warning", "error"] satisfies Tone[];

const isInfo = (value: unknown) => isRecord(value) && isString(value.text) && TONES.includes(value.tone);

const isAccess = (value: unknown) =>
  isRecord(value) &&
  isNullableString(value.program) &&
  Array.isArray(value.settings) &&
  value.settings.every(isString) &&
  isNullableString(value.version);

const isProgram = (value: unknown) =>
  isRecord(value) &&
  (value.state === "stopped" ? isString(value.message) : ["idle", "starting", "running", "waiting"].some((state) => state === value.state));

const isSizeRange = (value: unknown) => isRecord(value) && isTileSize(value.min) && isTileSize(value.max);

const ACCOUNT_FIELDS: unknown[] = ["email", "username", "password", "code"] satisfies AccountField[];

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
      return (
        (value.optionsFrom === undefined ? isString(value.default) : isString(value.optionsFrom) && value.default === null) &&
        isOptions(value.options)
      );
    case "place":
      return value.default === null || value.default === "weather";
    case "info":
      return isString(value.from);
    case "secret":
      return isOptional(value.optional, "boolean");
    case "account":
      return Array.isArray(value.fields) && value.fields.length > 0 && value.fields.every((field) => ACCOUNT_FIELDS.includes(field));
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
    typeof value.allowedBefore === "boolean" &&
    typeof value.replaced === "boolean" &&
    typeof value.keepsSecrets === "boolean" &&
    (value.program === null || isProgram(value.program)) &&
    isNullableString(value.note) &&
    isObject(value.values) &&
    isObject(value.given) &&
    isNullableString(value.error) &&
    typeof value.revision === "number"
  );
}

/**
 * Checks what a widget's program gives its settings page.
 * @param value - Anything received from the Rust side; the event also carries `widget`.
 * @returns Whether `value` can be used as its lists and lines.
 */
export function isExternalLive(value: unknown): value is ExternalLive {
  return (
    isRecord(value) &&
    isRecord(value.options) &&
    Object.values(value.options).every(isOptions) &&
    isRecord(value.info) &&
    Object.values(value.info).every(isInfo) &&
    isRecord(value.accounts) &&
    Object.values(value.accounts).every(isString)
  );
}
