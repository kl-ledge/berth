/**
 * Device-pixel geometry for small pictograms and images, so they land on whole screen
 * pixels at any Windows scale (100, 125, 150 %) and any bar scale.
 *
 * A 16 px icon at 125 % covers 20 device pixels; drawn from a 24-unit view box with a
 * 1.8 stroke it puts each line across two pixel rows, which the webview blurs. Here the
 * box is a whole number of device pixels, the stroke a whole number of pixels, and each
 * line sits where that stroke fills whole pixels.
 * @packageDocumentation
 */

/** The size of the design grid the pictograms are drawn on. */
export const DESIGN_UNITS = 16;
/** Stroke over size, from the mockup: 1.8 on a 24-unit box. */
const STROKE_RATIO = 1.8 / 24;

/** A pictogram's box in device pixels, and how to place lines on it. */
export interface PixelGrid {
  /** Side of the box in device pixels; also the side of its view box. */
  px: number;
  /** Side of the box in CSS pixels, so that it covers exactly `px` device pixels. */
  css: number;
  /** Stroke width in device pixels, at least 1. */
  stroke: number;
  /**
   * Where a line of the stroke goes: a coordinate of the 16-unit design, in device pixels,
   * moved to the nearest spot where the stroke covers whole pixels.
   */
  at: (units: number) => number;
  /** A coordinate of the 16-unit design rounded to a pixel edge, for fills. */
  edge: (units: number) => number;
}

/**
 * The device-pixel grid of a square pictogram.
 * @param cssSize - Its side in CSS pixels, before any scale (16 for the bar's icons).
 * @param scale - Device pixels per CSS pixel: the screen's ratio times any CSS zoom. A
 * value that is not a positive number counts as 1.
 * @returns The grid, its sizes and its snapping.
 */
export function pixelGrid(cssSize: number, scale: number): PixelGrid {
  const ratio = Number.isFinite(scale) && scale > 0 ? scale : 1;
  const px = Math.max(1, Math.round(cssSize * ratio));
  const stroke = Math.max(1, Math.round(px * STROKE_RATIO));
  const unit = px / DESIGN_UNITS;
  // An odd stroke fills whole pixels when centred on a pixel, an even one on an edge.
  const at = stroke % 2 === 1 ? (u: number) => Math.floor(u * unit) + 0.5 : (u: number) => Math.round(u * unit);
  return { px, css: px / ratio, stroke, at, edge: (u) => Math.round(u * unit) };
}

/**
 * The side, in device pixels, to show a square image in a slot of `slot` device pixels.
 * An image whose own size is within an eighth of the slot keeps it, one pixel for one
 * (tray icons come at the size their application picked for the screen); any other
 * is scaled to the slot.
 * @param natural - The image's own width in pixels; 0 while it is not known.
 * @param slot - The slot's side in whole device pixels.
 * @returns The side to draw it at.
 */
export function imagePixels(natural: number, slot: number): number {
  if (natural <= 0) return slot;
  return Math.abs(natural - slot) <= slot / 8 ? natural : slot;
}


/** Below this, in device pixels, a box counts as already on a pixel edge. */
const EDGE_TOLERANCE = 1 / 64;

/**
 * How far, in device pixels, a box's content must move to start on a device pixel edge.
 * Chromium (so WebView2) draws an SVG or an image from its position rounded to a whole
 * CSS pixel, then times the screen's ratio: at 125 % a box at 129 CSS pixels starts at
 * 161.25 device pixels, and a line placed on whole pixels in it lands across two. Measured
 * with Playwright's Chromium at ratios 1, 1.25 and 1.5 under a CSS zoom of 0.75 to 1.1:
 * once moved by this, no line is grey (`tools/render/bar-icons.cjs`).
 * @param cssStart - The box's left or top in viewport CSS pixels (`getBoundingClientRect`).
 * @param ratio - The screen's device pixel ratio.
 * @returns The shift, from 0 up to (not including) 1.
 */
export function snapShift(cssStart: number, ratio: number): number {
  const origin = Math.round(cssStart) * ratio;
  const shift = Math.ceil(origin) - origin;
  return shift < EDGE_TOLERANCE || 1 - shift < EDGE_TOLERANCE ? 0 : shift;
}
