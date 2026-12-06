// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { Clock } from "./Clock";

const now = new Date(2026, 11, 6, 14, 32);

afterEach(cleanup);

test("small shows only the dial", () => {
  render(<Clock size="small" data={null} now={now} />);
  expect(screen.queryByText("14:32")).toBeNull();
});

test("wide shows time, weekday and date", () => {
  render(<Clock size="wide" data={null} now={now} />);
  expect(screen.getByText("14:32")).toBeTruthy();
  expect(screen.getByText("Dimanche")).toBeTruthy();
  expect(screen.getByText("6 décembre")).toBeTruthy();
});

test("large shows the full date", () => {
  render(<Clock size="large" data={null} now={now} />);
  expect(screen.getByText("14:32")).toBeTruthy();
  expect(screen.getByText("dimanche 6 décembre")).toBeTruthy();
});

test("dial is labelled for screen readers", () => {
  render(<Clock size="small" data={null} now={now} />);
  expect(screen.getByRole("img", { name: "14 h 32" })).toBeTruthy();
});
