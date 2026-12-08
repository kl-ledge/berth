// @vitest-environment jsdom
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { PixelImage } from "./PixelImage";

const SRC = "data:image/png;base64,AAAA";

function setRatio(ratio: number) {
  Object.defineProperty(window, "devicePixelRatio", { configurable: true, value: ratio });
}

/** Renders the image, then loads it as a bitmap `natural` pixels wide. */
function shown(natural: number, zoom?: number) {
  const { container } = render(<PixelImage src={SRC} zoom={zoom} />);
  const img = container.querySelector("img") as HTMLImageElement;
  Object.defineProperty(img, "naturalWidth", { configurable: true, value: natural });
  fireEvent.load(img);
  return Number.parseFloat(img.style.width);
}

afterEach(() => {
  cleanup();
  setRatio(1);
});

test("shows a tray icon one pixel for one when the app made it for this screen", () => {
  setRatio(1.25);
  // 20 device pixels: what an application gives at 125 %.
  expect(shown(20)).toBeCloseTo(16, 3);
  // In a bar at 110 % the slot is 22 pixels; the 20-pixel icon stays 20.
  expect(shown(20, 1.1)).toBeCloseTo(20 / 1.375, 3);
});

test("scales an icon of another size to whole device pixels", () => {
  setRatio(1.25);
  expect(shown(32)).toBeCloseTo(16, 3);
  setRatio(1.5);
  expect(shown(16, 0.9)).toBeCloseTo(22 / 1.35, 3);
});

test("fills the slot's whole pixels before the image has loaded", () => {
  setRatio(1.25);
  const { container } = render(<PixelImage src={SRC} zoom={1.1} />);
  expect(Number.parseFloat((container.querySelector("img") as HTMLImageElement).style.width)).toBeCloseTo(22 / 1.375, 3);
});
