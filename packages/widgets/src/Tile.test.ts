import { expect, test } from "vitest";
import { tileDimensions } from "./Tile";

test("a tile covers its cells and the gutters between them", () => {
  expect(tileDimensions("1x4")).toEqual({ width: 142, height: 642 });
  expect(tileDimensions("4x2")).toEqual({ width: 610, height: 314 });
});

test("the three old names keep their dimensions", () => {
  expect(tileDimensions("small")).toEqual({ width: 142, height: 150 });
  expect(tileDimensions("wide")).toEqual({ width: 298, height: 150 });
  expect(tileDimensions("large")).toEqual({ width: 298, height: 314 });
});
