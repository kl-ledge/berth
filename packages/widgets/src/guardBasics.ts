/**
 * The smallest runtime checks shared by every guard of `./snapshotGuards` and
 * `./barGuards`.
 */

/**
 * Whether `value` is a non-null object, so its keys can be read.
 * @param value - Anything received over IPC.
 * @returns `true` when `value` is a record.
 */
export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/**
 * Whether `value` is `null` or a string.
 * @param value - Anything received over IPC.
 * @returns `true` for `null` and for strings.
 */
export const isNullableString = (value: unknown) => value === null || typeof value === "string";

/**
 * Whether `value` is `null` or a boolean.
 * @param value - Anything received over IPC.
 * @returns `true` for `null` and for booleans.
 */
export const isNullableBoolean = (value: unknown) => value === null || typeof value === "boolean";
