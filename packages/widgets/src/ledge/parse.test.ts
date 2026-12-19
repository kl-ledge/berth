import { expect, test } from "vitest";
import { parseLedge, sinceLabel, waiting, type LedgeData, type LedgeSession } from "./parse";

const session = (over: Partial<LedgeSession> = {}): LedgeSession => ({
  id: "s1",
  name: "Iris",
  tool: "claude",
  project: "berth",
  status: "working",
  question: null,
  since: "2026-12-19T10:00:00Z",
  ...over,
});

test("parseLedge refuses a wrong shape", () => {
  expect(parseLedge(undefined)).toBeNull();
  expect(parseLedge("ok")).toBeNull();
  expect(parseLedge({ state: "broken", sessions: [] })).toBeNull();
  expect(parseLedge({ state: "ok", sessions: [{ ...session(), id: undefined }] })).toBeNull();
});

test("parseLedge keeps a valid value as is", () => {
  const data: LedgeData = { state: "ok", sessions: [session({ status: "waiting", question: "Go ?" })] };
  expect(parseLedge(data)).toEqual(data);
});

test("parseLedge drops a session with an unknown status but keeps the others", () => {
  const raw = { state: "ok", sessions: [session({ id: "a" }), { ...session({ id: "b" }), status: "nap" }, session({ id: "c" })] };
  expect(parseLedge(raw)?.sessions.map((s) => s.id)).toEqual(["a", "c"]);
});

test("sinceLabel writes a short French age", () => {
  const at = (iso: string) => sinceLabel("2026-12-19T10:00:00Z", new Date(iso));
  expect(at("2026-12-19T10:04:30Z")).toBe("4 min");
  expect(at("2026-12-19T10:00:30Z")).toBe("à l'instant");
  expect(at("2026-12-19T12:10:00Z")).toBe("2 h");
  expect(at("2026-12-22T10:00:00Z")).toBe("3 j");
});

test("waiting keeps only the waits, in input order", () => {
  const sessions = [
    session({ id: "a", status: "waiting" }),
    session({ id: "b", status: "idle" }),
    session({ id: "c", status: "waiting" }),
  ];
  expect(waiting({ state: "ok", sessions }).map((s) => s.id)).toEqual(["a", "c"]);
});
