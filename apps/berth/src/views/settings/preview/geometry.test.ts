import { describe, expect, test } from "vitest";
import { previewGeometry, zoneOf } from "./geometry";
import { settingsWith } from "../testing";

const KINDS = ["music", "network"];

describe("previewGeometry", () => {
  test("the fixture's screen", () => {
    const g = previewGeometry(settingsWith(), KINDS);
    expect(g.barH).toBe(15);
    expect(g.tiles).toEqual([
      { x: 8, y: 17, w: 34, h: 34 },
      { x: 46, y: 17, w: 72, h: 34 },
      { x: 8, y: 55, w: 72, h: 72 },
      { x: 84, y: 55, w: 34, h: 34 },
    ]);
    expect(g.win).toEqual({ x: 170, y: 39, w: 200, h: 128 });
    expect(g.dock).toEqual({ icon: 12, gap: 3, h: 20, bottom: 6, hidden: false });
    expect(g.zones).toEqual({
      topbar: { x: 2, y: 1, w: 436, h: 15 },
      appearance: { x: 4, y: 17, w: 432, h: 214 },
      widgets: { x: 4, y: 13, w: 122, h: 122 },
      windows: { x: 163, y: 35, w: 214, h: 136 },
      dock: { x: 130, y: 234, w: 180, h: 30 },
    });
  });

  test("sizes follow the bar, tiles and dock", () => {
    const a = previewGeometry(settingsWith({ barPct: 150, widgetPct: 150 }), KINDS);
    expect(a.barH).toBe(20);
    expect(a.tiles[1]).toEqual({ x: 63, y: 22, w: 106, h: 51 });
    const b = previewGeometry(settingsWith({ dockPct: 75, dockGap: 24 }), KINDS);
    expect(b.dock).toMatchObject({ icon: 9, gap: 6, h: 17 });
  });

  test("a dock that always hides is half out", () => {
    expect(previewGeometry(settingsWith({ dockHide: "always" }), KINDS).dock).toMatchObject({ hidden: true, bottom: -10 });
    expect(previewGeometry(settingsWith({ dockHide: "always", dockPct: 75 }), KINDS).dock).toMatchObject({ hidden: true, bottom: -9 });
  });

  test("the window zone follows the margin", () => {
    expect(previewGeometry(settingsWith({ windowGap: 0 }), KINDS).zones.windows).toEqual({ x: 168, y: 35, w: 204, h: 136 });
    expect(previewGeometry(settingsWith({ windowGap: 24 }), KINDS).zones.windows).toEqual({ x: 156, y: 35, w: 228, h: 136 });
  });

  test("chips", () => {
    expect(previewGeometry(settingsWith(), ["music", "network"]).chips).toEqual([
      { kind: "music", w: 34, accent: true },
      { kind: "network", w: 22, accent: false },
    ]);
  });
});

test("zoneOf", () => {
  expect(zoneOf("appearance")).toBe("appearance");
  expect(zoneOf("topbar")).toBe("topbar");
  expect(zoneOf("dock")).toBe("dock");
  for (const p of ["widgets", "weather", "aircraft", "lol"] as const) expect(zoneOf(p)).toBe("widgets");
  expect(zoneOf("windows")).toBe("windows");
  expect(zoneOf("general")).toBeNull();
  expect(zoneOf("about")).toBeNull();
});
