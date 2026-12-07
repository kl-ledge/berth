// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { Clock, formatBarDate, formatBarTime } from "./Clock";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

test("formats the date as « dim. 6 déc. »", () => {
  expect(formatBarDate(new Date(2026, 11, 6, 14, 32))).toBe("dim. 6 déc.");
  expect(formatBarDate(new Date(2027, 0, 1, 0, 0))).toBe("ven. 1 janv.");
});

test("formats the time on 24 hours with two digits", () => {
  expect(formatBarTime(new Date(2026, 11, 6, 14, 32))).toBe("14:32");
  expect(formatBarTime(new Date(2026, 11, 6, 9, 5))).toBe("09:05");
});

test("the clock shows the date, then the time", () => {
  vi.useFakeTimers({ now: new Date(2026, 11, 6, 14, 32, 10) });
  const { container } = render(<Clock />);
  expect(container.textContent).toBe("dim. 6 déc.14:32");
  expect(container.querySelector("time")?.getAttribute("datetime")).toBe("2026-12-06T14:32");
});
