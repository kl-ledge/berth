import { expect, test } from "vitest";
import { formatRate, splitRate } from "./format";

test("formatRate", () => {
  expect(formatRate(0)).toBe("0,0 Ko/s");
  expect(formatRate(999)).toBe("1,0 Ko/s");
  expect(formatRate(999_999)).toBe("1,0 Mo/s"); // rounds to 1 000 Ko/s: shown in Mo/s
  expect(formatRate(12_400_000)).toBe("12,4 Mo/s");
});

test("splitRate keeps the number and the unit apart, in a given unit", () => {
  expect(splitRate(12_400_000)).toEqual({ value: "12,4", unit: "Mo/s" });
  expect(splitRate(1_100_000, "Mo/s")).toEqual({ value: "1,1", unit: "Mo/s" });
  expect(splitRate(500_000, "Mo/s")).toEqual({ value: "0,5", unit: "Mo/s" });
  expect(splitRate(2_000, "Ko/s")).toEqual({ value: "2,0", unit: "Ko/s" });
});
