import { describe, expect, test } from "vitest";
import { pixelGrid, type PixelGrid } from "../../lib/pixels";
import { batteryGlyph, networkGlyph, volumeGlyph, volumeLevel, type Glyph, type VolumeLevel } from "./glyphs";

/** Screens at 100, 125, 150 % times a bar at 75 to 150 %, and the panels' own scales. */
const GRIDS: PixelGrid[] = [1, 1.25, 1.5].flatMap((dpr) => [75, 90, 100, 110, 125, 150].map((pct) => pixelGrid(16, (dpr * pct) / 100)));
const LEVELS: VolumeLevel[] = ["muted", "silent", "low", "medium", "high"];

/**
 * Every horizontal and vertical segment of a glyph's stroked parts, as the coordinate that
 * must fill whole pixels: the y of an `H`, the x of a `V`. Paths use absolute commands.
 */
function axisLines(glyph: Glyph): number[] {
  const out: number[] = [];
  for (const part of glyph.parts) {
    if (part.fill) continue;
    const tokens = part.d.match(/[A-Za-z]|-?\d*\.?\d+/g) ?? [];
    let x = 0;
    let y = 0;
    let start = [0, 0];
    for (let i = 0; i < tokens.length; i++) {
      const command = tokens[i];
      const num = (k: number) => Number(tokens[i + k]);
      if (command === "M") [x, y] = [num(1), num(2)];
      if (command === "M") start = [x, y];
      if (command === "L") [x, y] = [num(1), num(2)];
      if (command === "H") {
        out.push(y);
        x = num(1);
      }
      if (command === "V") {
        out.push(x);
        y = num(1);
      }
      if (command === "A") [x, y] = [num(6), num(7)];
      if (command === "Z") [x, y] = start as [number, number];
    }
  }
  return out;
}

/** Whether a line of `stroke` pixels centred on `at` covers whole pixels. */
const crisp = (at: number, stroke: number) => Number.isInteger(at - stroke / 2);

describe("volumeLevel", () => {
  test("follows the level like Windows: none, low, medium, high, by thirds", () => {
    const at = (percent: number) => volumeLevel({ percent, muted: false });
    expect([0, 1, 33, 34, 66, 67, 100].map(at)).toEqual(["silent", "low", "low", "medium", "medium", "high", "high"]);
  });

  test("is muted whatever the level once the sound is cut", () => {
    expect(volumeLevel({ percent: 80, muted: true })).toBe("muted");
  });
});

describe("volumeGlyph", () => {
  test("draws one wave more per level, and a cross when muted", () => {
    const grid = pixelGrid(16, 1);
    const waves = (level: VolumeLevel) => volumeGlyph(level, grid).parts.filter((p) => p.role === "wave").length;
    expect(LEVELS.map(waves)).toEqual([0, 0, 1, 2, 3]);
    expect(volumeGlyph("muted", grid).parts.some((p) => p.role === "cross")).toBe(true);
    expect(volumeGlyph("high", grid).parts.some((p) => p.role === "cross")).toBe(false);
  });
});

describe("networkGlyph", () => {
  const grid = pixelGrid(16, 1);
  const dim = (glyph: Glyph) => glyph.parts.filter((p) => p.dim).length;

  test("lights the Wi-Fi's dot and arcs up to its bars, the rest dimmed", () => {
    expect([0, 1, 2, 3, 4].map((bars) => dim(networkGlyph({ kind: "wifi", bars }, grid)))).toEqual([4, 3, 2, 1, 0]);
  });

  test("strikes out a dimmed Wi-Fi when offline", () => {
    const glyph = networkGlyph({ kind: "offline" }, grid);
    expect(dim(glyph)).toBe(4);
    expect(glyph.parts.some((p) => p.role === "slash" && !p.dim)).toBe(true);
  });

  test("draws the cable for a wired or unknown network", () => {
    expect(networkGlyph({ kind: "wired" }, grid).name).toBe("wired");
    expect(networkGlyph({ kind: "unknown" }, grid).name).toBe("wired");
    expect(dim(networkGlyph({ kind: "wired" }, grid))).toBe(0);
  });
});

describe("batteryGlyph", () => {
  test("keeps the charge bar a fifth of the icon high, whatever the stroke", () => {
    for (const grid of GRIDS) {
      const fill = batteryGlyph(100, false, grid).parts.find((p) => p.fill);
      const ys = [...(fill?.d ?? "").matchAll(/V(-?[\d.]+)/g)].map((m) => Number(m[1]));
      const top = Number(fill?.d.match(/^M[\d.]+ ([\d.]+)/)?.[1]);
      expect((ys[0] ?? 0) - top, `${grid.px} px`).toBeGreaterThanOrEqual(Math.max(2, Math.round(grid.px / 5)));
    }
  });

  test("fills whole pixels, none when empty and the whole inside when full", () => {
    for (const grid of GRIDS) {
      const width = (percent: number) => {
        const fill = batteryGlyph(percent, false, grid).parts.find((p) => p.fill);
        if (!fill) return 0;
        const [x0, x1] = [...fill.d.matchAll(/[MH](-?[\d.]+)/g)].map((m) => Number(m[1]));
        expect(Number.isInteger(x0) && Number.isInteger(x1)).toBe(true);
        return (x1 ?? 0) - (x0 ?? 0);
      };
      expect(width(0)).toBe(0);
      expect(width(1)).toBeGreaterThanOrEqual(1);
      expect(width(50)).toBeLessThan(width(100));
      expect(width(130)).toBe(width(100));
    }
  });

  test("adds a bolt over the same battery while the charger is plugged in", () => {
    for (const grid of GRIDS) {
      const unplugged = batteryGlyph(60, false, grid).parts;
      const plugged = batteryGlyph(60, true, grid).parts;
      expect(unplugged.some((p) => p.role === "bolt")).toBe(false);
      expect(plugged.slice(0, -1)).toEqual(unplugged);
      expect(plugged.at(-1)).toMatchObject({ role: "bolt", fill: true });
    }
  });

  test("keeps the bolt on an empty battery", () => {
    expect(batteryGlyph(0, true, pixelGrid(16, 1)).parts.map((p) => p.role)).toEqual(["body", "bolt"]);
  });
});

// The Wi-Fi fan is arcs and a dot: no straight line to place.
test("every straight line of every pictogram fills whole pixels, at every scale", () => {
  for (const grid of GRIDS) {
    const glyphs = [...LEVELS.map((level) => volumeGlyph(level, grid)), networkGlyph({ kind: "wired" }, grid), batteryGlyph(60, true, grid)];
    for (const glyph of glyphs) {
      const lines = axisLines(glyph);
      expect(lines.length).toBeGreaterThan(0);
      for (const at of lines) expect(crisp(at, grid.stroke), `${glyph.name} at ${grid.px} px: ${at}`).toBe(true);
    }
  }
});

test("every pictogram stays inside its box", () => {
  for (const grid of GRIDS) {
    for (const glyph of [volumeGlyph("high", grid), networkGlyph({ kind: "wifi", bars: 4 }, grid), batteryGlyph(100, true, grid)]) {
      for (const part of glyph.parts) {
        for (const value of (part.d.match(/-?\d*\.?\d+/g) ?? []).map(Number)) {
          expect(value).toBeGreaterThanOrEqual(0);
          expect(value).toBeLessThanOrEqual(grid.px);
        }
      }
    }
  }
});
