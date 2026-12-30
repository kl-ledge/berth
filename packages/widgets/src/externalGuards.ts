/** Runtime checks for the installed widgets of a snapshot. */

import { isNullableString, isRecord } from "./guardBasics";
import type { ExternalSetting, ExternalWidget } from "./snapshot";

const SIZES: readonly unknown[] = ["small", "wide", "large"];

const isOption = (value: unknown) => isRecord(value) && typeof value.value === "string" && typeof value.label === "string";

function isSetting(value: unknown): value is ExternalSetting {
  if (!isRecord(value) || typeof value.id !== "string" || typeof value.label !== "string" || typeof value.menu !== "boolean") return false;
  switch (value.type) {
    case "text":
    case "date":
      return typeof value.default === "string";
    case "number":
      return (
        typeof value.default === "number" &&
        (value.min === undefined || typeof value.min === "number") &&
        (value.max === undefined || typeof value.max === "number")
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
    value.sizes.every((size) => SIZES.includes(size)) &&
    Array.isArray(value.settings) &&
    value.settings.every(isSetting) &&
    isRecord(value.values) &&
    !Array.isArray(value.values) &&
    isNullableString(value.error) &&
    typeof value.revision === "number"
  );
}
