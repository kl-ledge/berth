import { isRecord } from "../guardBasics";

/** Whether the tile has something to show (mirror of the Rust `ViewState`). */
export type MercedesState = "unset" | "waiting" | "ready" | "reauth";
/** The charge as the tile shows it (mirror of the Rust `Charge`). */
export type MercedesCharge = "charging" | "done" | "paused" | "plugged" | "unplugged" | "error";
/** The selected charge program (mirror of the Rust `Program`). */
export type MercedesProgram = "standard" | "instant" | "home" | "work";
/** The preheating as the tile shows it (mirror of the Rust `Preheat`). */
export type MercedesPreheat = "off" | "sending" | "on" | "failed";

/** What the Mercedes source publishes (mirror of the Rust `MercedesView`). */
export interface MercedesData {
  /** Whether the values can be shown: no account yet, signed in with no reading yet, up to date, or the account must sign in again. */
  state: MercedesState;
  /** A short name for the car (« EQA 250+ »). */
  car: string;
  /** State of charge, in percent. */
  soc: number | null;
  /** The charge. */
  charge: MercedesCharge | null;
  /** Charging power, in kW; only while charging. */
  powerKw: number | null;
  /** End of the charge as `HH:MM`; only while charging. */
  endTime: string | null;
  /** Whether the charge ends on another day than today. */
  endDay: boolean;
  /** Electric range, in km. */
  rangeKm: number | null;
  /** Charge limit, in percent. */
  limit: number | null;
  /** The selected program. */
  program: MercedesProgram | null;
  /** The preheating. */
  preheat: MercedesPreheat | null;
  /** Whether preheating can be started from Berth. */
  preheatAvailable: boolean;
  /** When the car measured the state of charge, in ms since the Unix epoch. */
  measuredAt: number | null;
  /** When Berth last heard from the car, in ms since the Unix epoch. */
  fetchedAt: number | null;
  /** While waiting: the last reading failed. */
  unreachable: boolean;
  /** When the car last sent anything, in ms since the Unix epoch: the age shown, as in the Mercedes me app. */
  updatedAt: number | null;
}

const STATES: readonly MercedesState[] = ["unset", "waiting", "ready", "reauth"];
const CHARGES: readonly MercedesCharge[] = ["charging", "done", "paused", "plugged", "unplugged", "error"];
const PROGRAMS: readonly MercedesProgram[] = ["standard", "instant", "home", "work"];
const PREHEATS: readonly MercedesPreheat[] = ["off", "sending", "on", "failed"];

/** Marks a field that does not fit. */
const BAD = Symbol("bad");

/** A nullable number: absent or `null` reads as `null`. */
function number(v: unknown): number | null | typeof BAD {
  if (v === undefined || v === null) return null;
  return typeof v === "number" && Number.isFinite(v) ? v : BAD;
}

/** A nullable string: absent or `null` reads as `null`. */
function text(v: unknown): string | null | typeof BAD {
  if (v === undefined || v === null) return null;
  return typeof v === "string" ? v : BAD;
}

/** A boolean: absent reads as `false`. */
function flag(v: unknown): boolean | typeof BAD {
  if (v === undefined) return false;
  return typeof v === "boolean" ? v : BAD;
}

/** One of `values`, or `null` when absent or `null`. */
function oneOf<T extends string>(values: readonly T[], v: unknown): T | null | typeof BAD {
  if (v === undefined || v === null) return null;
  return values.includes(v as T) ? (v as T) : BAD;
}

/**
 * Checks the raw JSON the Mercedes source publishes.
 * @param raw - The widget's entry of `snapshot.widgets`.
 * @returns The typed view, or `null` when it does not fit.
 */
export function parseMercedes(raw: unknown): MercedesData | null {
  if (!isRecord(raw)) return null;
  const state = oneOf(STATES, raw.state);
  if (state === null || state === BAD || typeof raw.car !== "string") return null;
  const view = {
    state,
    car: raw.car,
    soc: number(raw.soc),
    charge: oneOf(CHARGES, raw.charge),
    powerKw: number(raw.powerKw),
    endTime: text(raw.endTime),
    endDay: flag(raw.endDay),
    rangeKm: number(raw.rangeKm),
    limit: number(raw.limit),
    program: oneOf(PROGRAMS, raw.program),
    preheat: oneOf(PREHEATS, raw.preheat),
    preheatAvailable: flag(raw.preheatAvailable),
    measuredAt: number(raw.measuredAt),
    fetchedAt: number(raw.fetchedAt),
    unreachable: flag(raw.unreachable),
    updatedAt: number(raw.updatedAt),
  };
  return Object.values(view).includes(BAD) ? null : (view as MercedesData);
}
