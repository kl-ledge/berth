// @vitest-environment node
import { expect, test } from "vitest";
import source from "../../../../../examples/widgets/compte-a-rebours/view.js?raw";

/** What the example of the guide returns, before Rust reads it (`berth-core/src/external/bar.rs`). */
interface Line {
  parts: ({ icon: string } | { text: string; strong?: boolean })[];
  title: string;
}
type Bar = (given: { now: Date; settings: { titre: string; date: string } }) => Line | null;

const { bar } = (await import(/* @vite-ignore */ `data:text/javascript,${encodeURIComponent(source)}`)) as { bar: Bar };
const on = (date: string, titre = "Vacances") => bar({ now: new Date(2026, 11, 31, 22, 30), settings: { titre, date } });

test("the countdown's line is the days left, with the date in its tooltip", () => {
  const line = on("2027-02-13");
  expect(line?.parts).toEqual([{ icon: expect.stringMatching(/^M[MmLlHhVvCcSsQqTtAaZz\d .,-]+$/) as string }, { text: "44 j", strong: true }]);
  expect(line?.title).toBe("Vacances : samedi 13 février");
  expect(on("2026-12-31")?.parts[1]).toEqual({ text: "0 j", strong: true });
});

test("once the day is past, it has nothing to say", () => expect(on("2026-12-30")).toBeNull());

test("the longest title a person can type keeps the line within Rust's limits", () => {
  const line = on("2027-02-13", "👩".repeat(200));
  expect([...(line?.title ?? "")].length).toBeLessThanOrEqual(200);
  expect(JSON.stringify(line).length).toBeLessThan(16 * 1024);
});
