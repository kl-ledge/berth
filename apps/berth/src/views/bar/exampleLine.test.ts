// @vitest-environment node
import { expect, test, vi } from "vitest";
import source from "../../../../../examples/widgets/compte-a-rebours/view.js?raw";
import trial from "../../../../../docs/recette/essai-barre/view.js?raw";
import disksSource from "../../../../../examples/widgets/disque/view.js?raw";
import keptDisks from "../../../../../crates/berth-core/tests/fixtures/disks-line.json";
import kept from "../../../../../crates/berth-core/tests/fixtures/countdown-line.json";

/** What the example of the guide returns, before Rust reads it (`berth-core/src/external/bar.rs`). */
interface Line {
  parts: ({ icon: string } | { text: string; strong?: boolean })[];
  title: string;
}
type Bar = (given: { now: Date; settings: { titre: string; date: string } }) => Line | null;

const { bar } = (await import(/* @vite-ignore */ `data:text/javascript,${encodeURIComponent(source)}`)) as { bar: Bar };
const on = (date: string, titre = "Vacances") => bar({ now: new Date(2026, 11, 31, 22, 30), settings: { titre, date } });

test("the countdown's line is the days left, with the date in its tooltip", () => {
  // The same file is read by Rust, in `berth-core/tests/examples_guide.rs`.
  expect(on("2027-02-13")).toEqual(kept);
  expect(on("2026-12-31")?.parts[1]).toEqual({ text: "0 j", strong: true });
});

test("once the day is past, it has nothing to say", () => expect(on("2026-12-30")).toBeNull());

test("the longest title a person can type keeps the line within Rust's limits", () => {
  const line = on("2027-02-13", "👩".repeat(200));
  expect([...(line?.title ?? "")].length).toBeLessThanOrEqual(200);
  expect(JSON.stringify(line).length).toBeLessThan(16 * 1024);
});

test("what nobody sees in a title goes, as Rust would refuse the whole line; an emoji stays whole", () => {
  expect(on("2027-02-13", "Va\u00ADcan\u200Bces\u202E 👩‍💻\n")?.title).toBe("Vacances 👩‍💻 : samedi 13 février");
});

test("the widget of the acceptance list gives the line that its settings name", async () => {
  type Trial = (given: { now: Date; settings: { cas: string } }) => object | null;
  const view = (await import(/* @vite-ignore */ `data:text/javascript,${encodeURIComponent(trial)}`)) as { bar: Trial };
  const lineOf = (cas: string) => view.bar({ now: new Date(2026, 11, 31, 9, 5), settings: { cas } });
  expect(lineOf("courte")).toMatchObject({ parts: [{}, { text: "09:05" }] });
  expect(lineOf("longue")).toMatchObject({ parts: [{}, {}, { shrink: true }, { badge: "12" }] });
  expect(lineOf("clignote")).toMatchObject({ flash: true });
  expect(lineOf("rien")).toBeNull();
  expect(lineOf("refusee")).toMatchObject({ parts: [{}, { text: "" }] });
  expect(() => lineOf("erreur")).toThrow();
});

test("the disks' line is the free space, red when little is left, and its menu measures again", async () => {
  type Disks = (given: { data: object; settings: { disque: string | null } }) => { parts: object[]; title: string | null; menu: object[] };
  // Its view makes its elements as it loads; its line needs none.
  vi.stubGlobal("document", { createElement: () => ({}) });
  const view = (await import(/* @vite-ignore */ `data:text/javascript,${encodeURIComponent(disksSource)}`)) as { bar: Disks };
  vi.unstubAllGlobals();
  const Go = 1024 ** 3;
  const disks = [
    { name: "C:", free: 40 * Go, total: 476 * Go },
    { name: "D:", free: 1200 * Go, total: 1863 * Go },
  ];
  const lineOf = (data: object, disque: string | null = null) => view.bar({ data, settings: { disque } });
  expect(lineOf({ disks })).toEqual(keptDisks);
  expect(lineOf({ disks }, "D:").parts).toHaveLength(2);
  expect(lineOf({ disks }, "E:")).toMatchObject({ parts: [{}, { text: "Disque absent" }], title: null });
  expect(lineOf({})).toMatchObject({ parts: [{}, { text: "Mesure en cours…" }], menu: [{ action: "measure" }] });
});
