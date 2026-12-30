// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { ExternalWidget } from "../../../lib/snapshot";
import { snapshot } from "../testing";
import { InstalledWidgets } from "./InstalledWidgets";

const countdown = snapshot.external[0] as ExternalWidget;
const broken = snapshot.external[1] as ExternalWidget;
const bare = (changes: Partial<ExternalWidget>): ExternalWidget => ({ ...countdown, settings: [], ...changes });
const lines = () => [...document.querySelectorAll(".berth-xw .berth-row-desc")].map((el) => el.textContent);
const scrollIntoView = vi.fn();

beforeEach(() => {
  Element.prototype.scrollIntoView = scrollIntoView;
  scrollIntoView.mockClear();
});
afterEach(cleanup);

test("each widget shows its name, its version and author, or its error", () => {
  render(<InstalledWidgets widgets={[countdown, broken]} />);
  expect(screen.getByText("Widgets installés")).toBeTruthy();
  expect(screen.getByText("Faits par d’autres que Berth. Un dossier par widget.")).toBeTruthy();
  expect(screen.getByText("Compte à rebours")).toBeTruthy();
  expect(lines()).toEqual(["1.0.0 · Camille", "widget.json n'est pas lisible."]);
  expect(screen.getByText("widget.json n'est pas lisible.").classList).toContain("berth-error");
});

test("only the parts that exist are shown", () => {
  render(
    <InstalledWidgets
      widgets={[bare({ id: "a", author: null }), bare({ id: "b", version: null }), bare({ id: "c", version: null, author: null })]}
    />,
  );
  expect(lines()).toEqual(["1.0.0", "Camille"]);
});

test("the icon is the widget's, a box when it brings none", () => {
  render(<InstalledWidgets widgets={[countdown, broken]} />);
  const paths = [...document.querySelectorAll(".berth-xw-chip path")].map((el) => el.getAttribute("d"));
  expect(paths).toEqual([countdown.icon, "M4 8l8-4 8 4v8l-8 4-8-4zM4 8l8 4 8-4M12 12v8"]);
});

test("« Réglages » only for a widget with settings, and it goes to its section", () => {
  render(
    <div className="berth-set-body">
      <InstalledWidgets widgets={[countdown, broken]} />
      <section data-section="external:countdown">
        <input aria-label="Titre" />
      </section>
    </div>,
  );
  const buttons = screen.getAllByRole("button");
  expect(buttons.map((b) => b.textContent)).toEqual(["Réglages"]);
  fireEvent.click(buttons[0] as HTMLElement);
  expect(scrollIntoView.mock.instances[0]).toBe(document.querySelector("[data-section]"));
  expect(document.activeElement).toBe(screen.getByRole("textbox", { name: "Titre" }));
});

test("with no widget the group says so", () => {
  render(<InstalledWidgets widgets={[]} />);
  expect(screen.getByText("Aucun widget installé.")).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
});
