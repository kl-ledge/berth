import { expect, test } from "vitest";
import { formatCoords, parseCoords } from "./coords";

test("Google Maps' copy is read", () => {
  expect(parseCoords("45.76401, 4.83566")).toEqual({ latitude: 45.76401, longitude: 4.83566 });
  expect(parseCoords("  -33.8688,151.2093 ")).toEqual({ latitude: -33.8688, longitude: 151.2093 });
  expect(parseCoords("45.7 4.8")).toEqual({ latitude: 45.7, longitude: 4.8 });
});

test("French decimal commas are read when another separator splits the pair", () => {
  expect(parseCoords("45,7640; 4,8357")).toEqual({ latitude: 45.764, longitude: 4.8357 });
  expect(parseCoords("45,7640 4,8357")).toEqual({ latitude: 45.764, longitude: 4.8357 });
});

test("anything else, or out of range, is refused", () => {
  expect(parseCoords("")).toBeNull();
  expect(parseCoords("Lyon")).toBeNull();
  expect(parseCoords("45.7")).toBeNull();
  expect(parseCoords("95, 4")).toBeNull();
  expect(parseCoords("45, 200")).toBeNull();
  expect(parseCoords("45,7640, 4,8357")).toBeNull();
});

test("a position is written back the way Google Maps writes it", () => {
  expect(formatCoords({ latitude: 45.764, longitude: 4.8357 })).toBe("45.764, 4.8357");
});
