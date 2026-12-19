import { afterEach, describe, expect, it, vi } from "vitest";
import { loadNotes, parseNotes, parseWhatsNewParams } from "./notes";

afterEach(() => vi.unstubAllGlobals());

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
  it("fetches the version's file", async () => {
    const fetch = vi.fn(() => Promise.resolve(new Response(JSON.stringify({ version: "0.17.0", features: [{ title: "T", text: "X" }] }))));
    vi.stubGlobal("fetch", fetch);
    expect((await loadNotes("0.17.0"))?.version).toBe("0.17.0");
    expect(fetch).toHaveBeenCalledWith("/whats-new/0.17.0.json");
  });
  it("is null when the file is missing or broken", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(() => Promise.resolve(new Response("nope", { status: 404 }))),
    );
    expect(await loadNotes("0.17.0")).toBeNull();
    vi.stubGlobal(
      "fetch",
      vi.fn(() => Promise.resolve(new Response("{"))),
    );
    expect(await loadNotes("0.17.0")).toBeNull();
    vi.stubGlobal(
      "fetch",
      vi.fn(() => Promise.reject(new Error("offline"))),
    );
    expect(await loadNotes("0.17.0")).toBeNull();
  });
});
