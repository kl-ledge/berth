// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import type { SettingsPage } from "../../lib/ipc";
import { PartList } from "./PartList";
import { snapshot } from "./testing";

afterEach(cleanup);

const nav = () => screen.getByRole("navigation", { name: "Parties de Berth" });
const names = () =>
  within(nav())
    .queryAllByRole("button")
    .map((b) => {
      const id = b.getAttribute("aria-labelledby");
      return id ? document.getElementById(id)?.textContent : b.textContent;
    });
const group = () => screen.getByRole("button", { name: "Configuration" });

function list(page: SettingsPage, query = "", onSelect = vi.fn()) {
  return render(<PartList page={page} query={query} snapshot={snapshot} onSelect={onSelect} />);
}

test("lists the seven parts in the mockup order, Configuration folded under Widgets", () => {
  list("appearance");
  expect(names()).toEqual(["Apparence", "Barre du haut", "Dock", "Widgets", "Configuration", "Fenêtres", "Général", "À propos"]);
  expect(group().getAttribute("aria-expanded")).toBe("false");
});

test("each row shows its live summary", () => {
  list("appearance");
  const bar = screen.getByRole("button", { name: "Barre du haut" });
  expect(within(bar).getByText("100 % · 2 widgets")).toBeTruthy();
  expect(within(screen.getByRole("button", { name: "Apparence" })).getByText("Auto · Opaque")).toBeTruthy();
  expect(within(screen.getByRole("button", { name: "À propos" })).getByText("0.1.0")).toBeTruthy();
  const summary = document.getElementById(bar.getAttribute("aria-describedby") ?? "");
  expect(summary?.textContent).toBe("100 % · 2 widgets");
});

test("only the current part is marked", () => {
  list("dock");
  const current = within(nav())
    .getAllByRole("button")
    .filter((b) => b.getAttribute("aria-current") === "page");
  expect(current).toEqual([screen.getByRole("button", { name: "Dock" })]);
});

test("Configuration opens and closes, and is open on a widget's page", () => {
  list("appearance");
  fireEvent.click(group());
  expect(group().getAttribute("aria-expanded")).toBe("true");
  for (const label of ["Météo", "Avions", "League of Legends"]) expect(screen.getByRole("button", { name: label })).toBeTruthy();
  fireEvent.click(group());
  expect(screen.queryByRole("button", { name: "Météo" })).toBeNull();
  cleanup();

  list("weather");
  expect(group().getAttribute("aria-expanded")).toBe("true");
  expect(screen.getByRole("button", { name: "Météo" }).getAttribute("aria-current")).toBe("page");
  expect(screen.getByRole("button", { name: "Widgets" }).getAttribute("aria-current")).toBeNull();
  cleanup();

  const onSelect = vi.fn();
  const { rerender } = list("appearance", "", onSelect);
  expect(group().getAttribute("aria-expanded")).toBe("false");
  rerender(<PartList page="lol" query="" snapshot={snapshot} onSelect={onSelect} />);
  expect(group().getAttribute("aria-expanded")).toBe("true");
});

test("a query shows only the hits", () => {
  const { rerender } = list("appearance", "meteo");
  expect(names()).toEqual(["Widgets", "Météo"]);
  expect(screen.queryByRole("button", { name: "Configuration" })).toBeNull();
  rerender(<PartList page="appearance" query="dock" snapshot={snapshot} onSelect={vi.fn()} />);
  expect(names()).toEqual(["Dock"]);
  rerender(<PartList page="appearance" query="xyz" snapshot={snapshot} onSelect={vi.fn()} />);
  expect(names()).toEqual([]);
  expect(screen.getByText("Aucun réglage ne correspond.")).toBeTruthy();
});

test("the empty result is announced from a status region that is always there", () => {
  const { rerender } = list("appearance", "");
  const status = screen.getByRole("status");
  expect(status.textContent).toBe("");
  rerender(<PartList page="appearance" query="xyz" snapshot={snapshot} onSelect={vi.fn()} />);
  expect(screen.getByRole("status")).toBe(status);
  expect(status.textContent).toBe("Aucun réglage ne correspond.");
});

test("clicking a row selects its page", () => {
  const onSelect = vi.fn();
  list("appearance", "", onSelect);
  fireEvent.click(screen.getByRole("button", { name: "Fenêtres" }));
  expect(onSelect).toHaveBeenCalledWith("windows");
});
