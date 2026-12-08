import { describe, expect, test } from "vitest";
import { imagePixels, pixelGrid, snapShift } from "./pixels";

/** Every scale a bar icon meets: screens at 100, 125, 150 % times a bar at 75 to 150 %. */
const SCALES = [1, 1.25, 1.5].flatMap((dpr) => [75, 90, 100, 110, 125, 150].map((pct) => (dpr * pct) / 100));

describe("pixelGrid", () => {
  test("covers a whole number of device pixels, at every screen and bar scale", () => {
    for (const scale of SCALES) {
      const grid = pixelGrid(16, scale);
      expect(Number.isInteger(grid.px)).toBe(true);
      expect(grid.css * scale).toBeCloseTo(grid.px, 9);
      expect(Math.abs(grid.px - 16 * scale)).toBeLessThanOrEqual(0.5);
    }
  });

  test("gives 16, 20 and 24 device pixels at 100, 125 and 150 %", () => {
    expect([1, 1.25, 1.5].map((scale) => pixelGrid(16, scale).px)).toEqual([16, 20, 24]);
  });

  test("keeps a whole stroke of at least one pixel, close to the mockup's 1.8 on 24", () => {
    expect([1, 1.25, 1.5, 2].map((scale) => pixelGrid(16, scale).stroke)).toEqual([1, 2, 2, 2]);
    expect(pixelGrid(16, 0.75).stroke).toBe(1);
  });

  test("centres an odd stroke on a pixel and an even one on a pixel edge", () => {
    const thin = pixelGrid(16, 1);
    expect(thin.at(3)).toBe(3.5);
    expect(thin.at(3.4)).toBe(3.5);
    const thick = pixelGrid(16, 1.25);
    expect(thick.at(4)).toBe(5);
    expect(thick.at(4.3)).toBe(5);
  });

  test("maps the 16-unit design onto the grid, ends included", () => {
    const grid = pixelGrid(16, 1.5);
    expect(grid.edge(0)).toBe(0);
    expect(grid.edge(16)).toBe(24);
    expect(grid.edge(8)).toBe(12);
  });

  test("refuses a scale that is not a positive number by drawing at 100 %", () => {
    expect(pixelGrid(16, 0).px).toBe(16);
    expect(pixelGrid(16, Number.NaN).px).toBe(16);
  });
});

describe("imagePixels", () => {
  test("shows an image at its own size when that is close to the slot", () => {
    expect(imagePixels(20, 20)).toBe(20);
    expect(imagePixels(20, 22)).toBe(20);
    expect(imagePixels(24, 22)).toBe(24);
  });

  test("scales an image far from the slot to the slot's whole pixels", () => {
    expect(imagePixels(32, 20)).toBe(20);
    expect(imagePixels(16, 24)).toBe(24);
  });

  test("uses the slot while the image's size is not known", () => {
    expect(imagePixels(0, 20)).toBe(20);
  });
});

describe("snapShift", () => {
  test("finds where the webview puts a box, a whole CSS pixel times the ratio, and the way to the next device pixel", () => {
    // 128.75 CSS px is drawn from 129, which is 161.25 device pixels at 125 %.
    expect(snapShift(128.75, 1.25)).toBeCloseTo(0.75, 9);
    expect(snapShift(441, 1.25)).toBeCloseTo(0.75, 9);
    expect(snapShift(101, 1.5)).toBeCloseTo(0.5, 9);
  });

  test("leaves a box that already starts on a device pixel", () => {
    expect(snapShift(20, 1.25)).toBe(0);
    expect(snapShift(42.3, 1)).toBe(0);
    expect(snapShift(100.2, 1.5)).toBe(0);
  });
});
