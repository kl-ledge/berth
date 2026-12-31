// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { Range } from "./Range";

afterEach(cleanup);

const shown = () => [document.querySelector(".berth-range-value")?.textContent, screen.getByRole("slider").getAttribute("aria-valuetext")];

test("a value is shown and read out with its unit", () => {
  render(<Range label="Taille" value={50} min={0} max={100} step={5} unit="%" onCommit={() => undefined} />);
  expect(shown()).toEqual(["50 %", "50 %"]);
});

test("a row's own words replace the value, while it is dragged too", () => {
  const format = (value: number) => (value === 0 ? "Rien" : `${value} sur 100`);
  render(<Range label="Taille" value={0} min={0} max={100} step={5} unit="%" format={format} onCommit={() => undefined} />);
  expect(shown()).toEqual(["Rien", "Rien"]);
  fireEvent.pointerDown(screen.getByRole("slider"));
  fireEvent.change(screen.getByRole("slider"), { target: { value: "40" } });
  expect(shown()).toEqual(["40 sur 100", "40 sur 100"]);
});
