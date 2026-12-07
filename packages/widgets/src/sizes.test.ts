import { expect, test } from "vitest";
import { renderSize } from "./sizes";

test("renderSize keeps a declared size and falls back to the largest that fits", () => {
  expect(renderSize(["small", "wide"], "wide")).toBe("wide");
  expect(renderSize(["small", "wide"], "large")).toBe("wide");
  expect(renderSize(["wide", "large"], "small")).toBe("wide");
});
