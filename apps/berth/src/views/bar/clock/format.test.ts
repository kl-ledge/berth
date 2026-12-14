import { expect, test } from "vitest";
import { formatLongDate, formatMonthTitle } from "./format";

test("long date and month title start with a capital", () => {
  expect(formatLongDate(new Date(2026, 11, 14))).toBe("Lundi 14 décembre 2026");
  expect(formatMonthTitle(2026, 11)).toBe("Décembre 2026");
  expect(formatMonthTitle(2027, 0)).toBe("Janvier 2027");
});
