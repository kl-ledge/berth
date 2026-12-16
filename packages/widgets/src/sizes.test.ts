import { expect, test } from "vitest";
import { SIZE_LABELS, renderSize } from "./sizes";

test("renderSize keeps a declared size and falls back to the largest that fits", () => {
  expect(renderSize(["small", "wide"], "wide")).toBe("wide");
  expect(renderSize(["small", "wide"], "large")).toBe("wide");
  expect(renderSize(["wide", "large"], "small")).toBe("wide");
});

test("SIZE_LABELS names the sizes 1×1, 2×1, 2×2", () => {
  expect(SIZE_LABELS).toEqual({ small: "1×1", wide: "2×1", large: "2×2" });
});
