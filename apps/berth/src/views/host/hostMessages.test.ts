import { expect, test } from "vitest";
import fixture from "../../../../../crates/berth-core/tests/fixtures/snapshot.json";
import { parseHostMessage } from "./hostMessages";

const show = {
  type: "show",
  widget: fixture.external[0],
  size: "2x1",
  now: new Date(2026, 11, 31),
  data: { score: 1 },
  phase: "live",
  root: { theme: "dark", accent: { "--at-coral": "#d6543d" } },
};

test("the messages of the two pages pass as they are", () => {
  for (const message of [show, { type: "hello" }, ...["failed", "answered", "stuck"].map((event) => ({ type: "life", event }))])
    expect(parseHostMessage(message)).toEqual(message);
});

test("anything else is null", () => {
  const odd = [null, undefined, "hello", 4, [], {}, { type: "press" }, { type: "life" }, { type: "life", event: "stopped" }];
  for (const data of odd) expect(parseHostMessage(data)).toBeNull();
  for (const wrong of [
    { widget: {} },
    { size: "9x9" },
    { size: 2 },
    { now: "2026-12-31" },
    { phase: "gone" },
    { root: null },
    { root: { theme: "blue", accent: {} } },
    { root: { theme: "dark", accent: { "--at-coral": 3 } } },
    { root: { theme: "dark", accent: { "background-image": "url(x)" } } },
  ])
    expect(parseHostMessage({ ...show, ...wrong }), JSON.stringify(wrong)).toBeNull();
});

test("a bar's messages are read, whatever the line; an unknown reason is not", () => {
  for (const message of [
    { type: "line", line: null },
    { type: "line", line: { parts: [] } },
    { type: "bad", why: "noBar" },
  ])
    expect(parseHostMessage(message)).toEqual(message);
  expect(parseHostMessage({ type: "line" })).toBeNull();
  expect(parseHostMessage({ type: "line", line: undefined })).toBeNull();
  expect(parseHostMessage({ type: "bad", why: "odd" })).toBeNull();
});
