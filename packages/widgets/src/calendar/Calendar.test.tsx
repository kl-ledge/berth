// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { Calendar } from "./Calendar";

const now = new Date(2026, 11, 6, 14, 32);

afterEach(cleanup);

test("small shows the weekday, the day number and the month", () => {
  render(<Calendar size="small" data={null} now={now} />);
  expect(screen.getByText("DIMANCHE")).toBeTruthy();
  expect(screen.getByText("6")).toBeTruthy();
  expect(screen.getByText("décembre")).toBeTruthy();
});

test("wide shows the month, the week and the grid", () => {
  render(<Calendar size="wide" data={null} now={now} />);
  expect(screen.getByText("Décembre")).toBeTruthy();
  expect(screen.getByText("semaine 49")).toBeTruthy();
  expect(screen.getByText("31")).toBeTruthy();
});

test("large shows the month, the week and the grid", () => {
  render(<Calendar size="large" data={null} now={now} />);
  expect(screen.getByText("Décembre")).toBeTruthy();
  expect(screen.getByText("semaine 49")).toBeTruthy();
});

test("today carries aria-current=date", () => {
  render(<Calendar size="large" data={null} now={now} />);
  const current = document.querySelector('[aria-current="date"]');
  expect(current?.textContent).toBe("6");
  expect(document.querySelectorAll('[aria-current="date"]')).toHaveLength(1);
});

test("today moves with now across midnight", () => {
  const { rerender } = render(<Calendar size="wide" data={null} now={new Date(2026, 11, 6, 23, 59)} />);
  rerender(<Calendar size="wide" data={null} now={new Date(2026, 11, 7, 0, 0)} />);
  expect(document.querySelector('[aria-current="date"]')?.textContent).toBe("7");
});

test("weekday initials are shown in French", () => {
  render(<Calendar size="large" data={null} now={now} />);
  expect(screen.getAllByText("M")).toHaveLength(2);
  expect(screen.getByText("L")).toBeTruthy();
});

test("only today is marked as filled with the accent", () => {
  render(<Calendar size="large" data={null} now={now} />);
  expect(Array.from(document.querySelectorAll(".berth-filled"), (day) => day.textContent)).toEqual(["6"]);
});
