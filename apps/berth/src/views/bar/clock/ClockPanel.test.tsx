// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { ClockPanel } from "./ClockPanel";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

/** Monday 14 December 2026, 16:00:33. */
const NOW = new Date(2026, 11, 14, 16, 0, 33);

function open(now: Date = NOW, focusFirst = false) {
  vi.useFakeTimers({ now });
  const onClose = vi.fn();
  render(
    <>
      <button type="button">Ailleurs</button>
      <button type="button" aria-haspopup="dialog">
        Horloge
      </button>
      <ClockPanel focusFirst={focusFirst} onClose={onClose} />
    </>,
  );
  const dialog = screen.getByRole("dialog", { name: "Date et heure" });
  const title = () => dialog.querySelector(".berth-clock-title")?.textContent;
  return { onClose, dialog, title };
}

const focusables = (root: HTMLElement) => Array.from(root.querySelectorAll<HTMLElement>("button:not([disabled])")).filter((e) => e.tabIndex >= 0);

test("shows the time to the second, the long date and the week", () => {
  const { dialog } = open();
  expect(dialog.textContent).toContain("16:00:33");
  expect(dialog.textContent).toContain("Lundi 14 décembre 2026");
  expect(dialog.textContent).toContain("Semaine 51");
});

test("the time moves on every second", () => {
  const { dialog } = open();
  act(() => vi.advanceTimersByTime(1000));
  expect(dialog.textContent).toContain("16:00:34");
});

test("the current month on six weeks, today marked, no « Aujourd'hui »", () => {
  const { dialog, title } = open();
  expect(title()).toBe("Décembre 2026");
  expect(dialog.querySelectorAll(".berth-clock-day")).toHaveLength(42);
  expect(dialog.querySelector('[aria-current="date"]')?.textContent).toBe("14");
  expect(screen.queryByRole("button", { name: "Aujourd'hui" })).toBeNull();
});

test("the arrows change month across the year; « Aujourd'hui » comes back", () => {
  const { dialog, title } = open();
  fireEvent.click(screen.getByRole("button", { name: "Mois suivant" }));
  expect(title()).toBe("Janvier 2027");
  expect(dialog.querySelector('[aria-current="date"]')).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Aujourd'hui" }));
  expect(title()).toBe("Décembre 2026");
  for (let i = 0; i < 12; i++) fireEvent.click(screen.getByRole("button", { name: "Mois précédent" }));
  expect(title()).toBe("Décembre 2025");
});

test("PageUp and PageDown change month", () => {
  const { dialog, title } = open();
  fireEvent.keyDown(dialog, { key: "PageUp" });
  expect(title()).toBe("Novembre 2026");
  fireEvent.keyDown(dialog, { key: "PageDown" });
  fireEvent.keyDown(dialog, { key: "PageDown" });
  expect(title()).toBe("Janvier 2027");
});

test("at midnight on 31 December the day moves, the month on display stays", () => {
  const { dialog, title } = open(new Date(2026, 11, 31, 23, 59, 59));
  act(() => vi.advanceTimersByTime(1000));
  expect(dialog.textContent).toContain("Vendredi 1 janvier 2027");
  expect(dialog.textContent).toContain("Semaine 53");
  expect(title()).toBe("Décembre 2026");
  expect(screen.getByRole("button", { name: "Aujourd'hui" })).toBeTruthy();
  expect(dialog.querySelector('[aria-current="date"]')?.textContent).toBe("1");
});

test("opened with the pointer, the dialog takes the focus", () => {
  const { dialog } = open();
  expect(document.activeElement).toBe(dialog);
});

test("opened from the keyboard, « Mois précédent » takes the focus", () => {
  open(NOW, true);
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Mois précédent" }));
});

test("Escape closes and asks for the focus back", () => {
  const { onClose, dialog } = open();
  fireEvent.keyDown(dialog, { key: "Escape" });
  expect(onClose).toHaveBeenCalledWith("escape");
});

test("a press outside closes, a press on a bar button with a popup does not", () => {
  const { onClose, dialog } = open();
  fireEvent.pointerDown(screen.getByRole("button", { name: "Horloge" }));
  fireEvent.pointerDown(dialog);
  expect(onClose).not.toHaveBeenCalled();
  fireEvent.pointerDown(screen.getByRole("button", { name: "Ailleurs" }));
  expect(onClose).toHaveBeenCalledWith("outside");
});

test("Tab and Shift+Tab cycle inside the panel", () => {
  const { dialog } = open();
  const stops = focusables(dialog);
  stops.at(-1)?.focus();
  fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Tab" });
  expect(document.activeElement).toBe(stops[0]);
  fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Tab", shiftKey: true });
  expect(document.activeElement).toBe(stops.at(-1));
});

test("after « Aujourd'hui », the panel keeps the focus, so Escape still closes it", () => {
  const { onClose, dialog } = open();
  fireEvent.click(screen.getByRole("button", { name: "Mois suivant" }));
  const today = screen.getByRole("button", { name: "Aujourd'hui" });
  today.focus();
  fireEvent.click(today);
  expect(dialog.contains(document.activeElement)).toBe(true);
  fireEvent.keyDown(document.activeElement as HTMLElement, { key: "Escape" });
  expect(onClose).toHaveBeenCalledWith("escape");
});

test("when midnight makes the month on display the current one, the focus stays in the panel", () => {
  const { dialog } = open(new Date(2026, 10, 30, 23, 59, 59));
  fireEvent.click(screen.getByRole("button", { name: "Mois suivant" }));
  screen.getByRole("button", { name: "Aujourd'hui" }).focus();
  act(() => vi.advanceTimersByTime(1000));
  expect(screen.queryByRole("button", { name: "Aujourd'hui" })).toBeNull();
  expect(dialog.contains(document.activeElement)).toBe(true);
});

test("the days carry their row for the cascade", () => {
  const { dialog } = open();
  const rows = Array.from(dialog.querySelectorAll<HTMLElement>(".berth-clock-day")).map((day) => day.style.getPropertyValue("--row"));
  expect(rows).toHaveLength(42);
  expect(rows.slice(0, 7)).toEqual(Array(7).fill("0"));
  expect(rows.slice(35)).toEqual(Array(7).fill("5"));
});
