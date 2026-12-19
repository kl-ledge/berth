import { afterEach, describe, expect, it, vi } from "vitest";
import { findNotes, loadNotes, parseNotes, parseWhatsNewParams } from "./notes";

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("parseWhatsNewParams", () => {
  it("reads versions newest first and the video", () => {
    expect(parseWhatsNewParams(new URLSearchParams("installed=0.19.1&versions=0.19.0,0.18.0&video=0.19.0"))).toEqual({
      installed: "0.19.1",
      versions: ["0.19.0", "0.18.0"],
      video: "0.19.0",
    });
  });
  it("has no video without the parameter", () => {
    expect(parseWhatsNewParams(new URLSearchParams("installed=0.17.3&versions=0.17.0"))?.video).toBeNull();
  });
  it("rejects a window without its installed version or versions", () => {
    expect(parseWhatsNewParams(new URLSearchParams("versions=0.17.0"))).toBeNull();
    expect(parseWhatsNewParams(new URLSearchParams("installed=0.17.3"))).toBeNull();
    expect(parseWhatsNewParams(new URLSearchParams("installed=0.17.3&versions="))).toBeNull();
  });
  it("reads nothing from the address a closed window loads", () => {
    expect(parseWhatsNewParams(new URLSearchParams("view=whats-new&themeset=dark&accentset=ff0000"))).toBeNull();
  });
});

describe("parseNotes", () => {
  it("rejects notes without features", () => expect(parseNotes({ version: "0.18.0", features: [] })).toBeNull());
  it("defaults the poster to 0", () => expect(parseNotes({ version: "0.18.0", features: [{ title: "T", text: "X" }] })?.poster).toBe(0));
  it("keeps the video and the poster", () => {
    expect(parseNotes({ version: "0.17.0", video: "0.17.0.webm", poster: 1.6, features: [{ title: "T", text: "X" }] })).toEqual({
      version: "0.17.0",
      video: "0.17.0.webm",
      poster: 1.6,
      features: [{ title: "T", text: "X" }],
    });
  });
  it("rejects a missing or empty field", () => {
    expect(parseNotes(null)).toBeNull();
    expect(parseNotes({ features: [{ title: "T", text: "X" }] })).toBeNull();
    expect(parseNotes({ version: "0.18.0", features: [{ title: "", text: "X" }] })).toBeNull();
    expect(parseNotes({ version: "0.18.0", features: [{ title: "T" }] })).toBeNull();
    expect(parseNotes({ version: "0.18.0", video: "", features: [{ title: "T", text: "X" }] })).toBeNull();
    expect(parseNotes({ version: "0.18.0", poster: "1", features: [{ title: "T", text: "X" }] })).toBeNull();
  });
});

describe("loadNotes", () => {
  it("reads the shipped notes without fetching them", async () => {
    const fetch = vi.fn();
    vi.stubGlobal("fetch", fetch);
    const notes = await loadNotes("0.17.0");
    expect(notes?.version).toBe("0.17.0");
    expect(notes?.video).toBe("0.17.0.webm");
    expect(notes?.poster).toBe(1.6);
    expect(notes?.features[0]?.title).toBe("Le widget Mercedes");
    expect(fetch).not.toHaveBeenCalled();
  });
  it("is null for a version that ships no notes", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    expect(await loadNotes("0.0.1")).toBeNull();
  });
});

describe("findNotes", () => {
  it("is null when the file is broken or invalid", () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    expect(findNotes("0.18.0", { "/w/0.18.0.json": "{" })).toBeNull();
    expect(findNotes("0.18.0", { "/w/0.18.0.json": JSON.stringify({ version: "0.18.0", features: [] }) })).toBeNull();
  });
  it("matches the whole file name", () => {
    const files = { "/w/10.17.0.json": JSON.stringify({ version: "10.17.0", features: [{ title: "T", text: "X" }] }) };
    vi.spyOn(console, "error").mockImplementation(() => {});
    expect(findNotes("0.17.0", files)).toBeNull();
    expect(findNotes("10.17.0", files)?.version).toBe("10.17.0");
  });
});
