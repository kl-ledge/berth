// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { Range, type RangeProps } from "./Range";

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

/** A slider's commits, with a hand on it. */
function draw(props: Partial<RangeProps> = {}) {
  const onCommit = vi.fn();
  render(<Range label="Rayon" value={10} min={0} max={30} step={5} unit="km" onCommit={onCommit} {...props} />);
  const slider = screen.getByRole("slider") as HTMLInputElement;
  return { onCommit, slider, drag: (value: string) => fireEvent.change(slider, { target: { value } }) };
}

test("a value between two steps shows as it is, on the nearest step, and is sent only once moved", () => {
  const { onCommit, slider, drag } = draw({ value: 7 });
  expect(shown()).toEqual(["7 km", "7 km"]);
  expect([slider.value, slider.style.getPropertyValue("--p")]).toEqual(["5", `${(5 / 30) * 100}%`]);
  fireEvent.pointerDown(slider);
  fireEvent.pointerUp(window);
  expect(onCommit).not.toHaveBeenCalled();
  fireEvent.pointerDown(slider);
  drag("10");
  fireEvent.pointerUp(window);
  expect(onCommit.mock.calls).toEqual([[10]]);
});

test("a step of 0.1 is shown with a comma and never sent as 0.30000000000000004", () => {
  const { onCommit, slider, drag } = draw({ value: 0.1, max: 1, step: 0.1 });
  expect(shown()).toEqual(["0,1 km", "0,1 km"]);
  fireEvent.pointerDown(slider);
  drag("0.2");
  drag(String(0.1 + 0.2));
  expect(shown()).toEqual(["0,3 km", "0,3 km"]);
  fireEvent.pointerUp(window);
  expect(onCommit.mock.calls).toEqual([[0.3]]);
});

test("a description is under the label and describes the slider; no unit leaves no space", () => {
  const { slider } = draw({ description: "Autour de la maison.", unit: "" });
  expect(document.getElementById(slider.getAttribute("aria-describedby") ?? "")?.textContent).toBe("Autour de la maison.");
  expect(screen.getByRole("slider", { name: "Rayon" })).toBe(slider);
  expect(shown()).toEqual(["10", "10"]);
});
