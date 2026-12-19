import { describe, expect, it } from "vitest";
import { parseNotes } from "./notes";

/** Every notes file the app ships, as text, by file name. */
const raw = import.meta.glob<string>("../../../public/whats-new/*.json", {
  query: "?raw",
  import: "default",
  eager: true,
});
/** The names of the files of the folder that are not notes (the videos). */
const others = Object.keys(import.meta.glob("../../../public/whats-new/*.webm", { query: "?url" })).map(base);

function base(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1);
}

const files = Object.entries(raw).map(([path, text]) => ({ name: base(path), text }));
const parts = (name: string) => name.split(".").map(Number);
const newest = [...files].sort((a, b) => {
  const [x, y] = [parts(a.name), parts(b.name)];
  return (y[0] ?? 0) - (x[0] ?? 0) || (y[1] ?? 0) - (x[1] ?? 0) || (y[2] ?? 0) - (x[2] ?? 0);
})[0];

describe("shipped what's new notes", () => {
  it("has at least one notes file", () => {
    expect(files.length).toBeGreaterThan(0);
  });

  for (const { name, text } of files) {
    it(`${name} is valid and named after its version`, () => {
      const notes = parseNotes(JSON.parse(text));
      expect(notes).not.toBeNull();
      expect(notes?.version).toBe(name.slice(0, -".json".length));
      expect(notes?.poster).toBeGreaterThanOrEqual(0);
    });
  }

  it("names, in the newest notes, a video that exists", () => {
    const notes = parseNotes(JSON.parse(newest?.text ?? "null"));
    if (notes?.video !== undefined) expect(others).toContain(notes.video);
  });
});
