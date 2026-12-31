import { expect, test } from "vitest";
import { cellsOf, isTileSize, renderSize, sizeLabel, widgetSizeOf } from "./sizes";

test("renderSize keeps a declared size and falls back to the largest that fits", () => {
  expect(renderSize(["small", "wide"], "wide")).toBe("wide");
  expect(renderSize(["small", "wide"], "large")).toBe("wide");
  expect(renderSize(["wide", "large"], "small")).toBe("wide");
});

test("a tile size is 1 to 8 columns by 1 to 8 rows", () => {
  for (const size of ["1x1", "2x1", "1x4", "8x8"]) expect(isTileSize(size)).toBe(true);
  for (const size of ["0x1", "9x1", "1x9", "02x1", "2×1", "2x", " 2x1", "2x1\n", "2x1x1", "10x1", "wide", 2, null, undefined]) {
    expect(isTileSize(size)).toBe(false);
  }
});

test("cellsOf reads columns, then rows, and the three old names", () => {
  expect(cellsOf("1x4")).toEqual({ cols: 1, rows: 4 });
  expect(cellsOf("small")).toEqual({ cols: 1, rows: 1 });
  expect(cellsOf("wide")).toEqual({ cols: 2, rows: 1 });
  expect(cellsOf("large")).toEqual({ cols: 2, rows: 2 });
});

test("widgetSizeOf gives the largest old size that fits in the tile", () => {
  expect((["1x1", "1x4"] as const).map(widgetSizeOf)).toEqual(["small", "small"]);
  expect((["2x1", "4x1"] as const).map(widgetSizeOf)).toEqual(["wide", "wide"]);
  expect((["2x2", "3x5"] as const).map(widgetSizeOf)).toEqual(["large", "large"]);
});

test("a size is named with a multiplication sign", () => {
  expect(sizeLabel("2x1")).toBe("2\u00d71");
});
