import { expect, test } from "vitest";
import { formatCoords, parseCoords } from "./coords";

test("Google Maps' copy is read", () => {
  expect(parseCoords("48.85661, 2.35222")).toEqual({ latitude: 48.85661, longitude: 2.35222 });
  expect(parseCoords("  -33.8688,151.2093 ")).toEqual({ latitude: -33.8688, longitude: 151.2093 });
  expect(parseCoords("48.8 2.3")).toEqual({ latitude: 48.8, longitude: 2.3 });
});

test("French decimal commas are read when another separator splits the pair", () => {
  expect(parseCoords("48,8566; 2,3522")).toEqual({ latitude: 48.8566, longitude: 2.3522 });
  expect(parseCoords("48,8566 2,3522")).toEqual({ latitude: 48.8566, longitude: 2.3522 });
});

test("anything else, or out of range, is refused", () => {
  expect(parseCoords("")).toBeNull();
  expect(parseCoords("Paris")).toBeNull();
  expect(parseCoords("48.8")).toBeNull();
  expect(parseCoords("95, 4")).toBeNull();
  expect(parseCoords("45, 200")).toBeNull();
  expect(parseCoords("48,8566, 2,3522")).toBeNull();
});

test("a position is written back the way Google Maps writes it", () => {
  expect(formatCoords({ latitude: 48.8566, longitude: 2.3522 })).toBe("48.8566, 2.3522");
});
