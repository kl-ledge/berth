// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { Segments } from "./Segments";

afterEach(cleanup);

const options = [
  { value: "km", label: "Kilomètres" },
  { value: "mi", label: "Miles" },
  { value: "nm", label: "Nautiques" },
];
function draw(value = "km", description?: string) {
  const onChange = vi.fn();
  render(<Segments label="Unité" description={description} options={options} value={value} onChange={onChange} />);
  return onChange;
}
const radio = (name: string) => screen.getByRole("radio", { name });

test("one group, its checked segment alone reached with Tab", () => {
  draw("mi", "Pour les distances.");
  const group = screen.getByRole("radiogroup", { name: "Unité" });
  expect(document.getElementById(group.getAttribute("aria-describedby") ?? "")?.textContent).toBe("Pour les distances.");
  expect(screen.getAllByRole("radio").map((el) => [el.textContent, el.getAttribute("aria-checked"), el.tabIndex])).toEqual([
    ["Kilomètres", "false", -1],
    ["Miles", "true", 0],
    ["Nautiques", "false", -1],
  ]);
});

test("a click sends the segment, unless it is the current one", () => {
  const onChange = draw();
  fireEvent.click(radio("Kilomètres"));
  fireEvent.click(radio("Miles"));
  expect(onChange.mock.calls).toEqual([["mi"]]);
});

test("the arrow keys move through the segments, round the ends, and choose", () => {
  const onChange = draw();
  radio("Kilomètres").focus();
  for (const key of ["ArrowRight", "ArrowDown", "ArrowRight", "ArrowLeft", "ArrowUp"]) fireEvent.keyDown(document.activeElement as Element, { key });
  // Each key goes on from the last one, though the snapshot still says « km ».
  expect(onChange.mock.calls).toEqual([["mi"], ["nm"], ["km"], ["nm"], ["mi"]]);
  expect(document.activeElement).toBe(radio("Miles"));
});

test("without a description, none is announced", () => {
  draw();
  expect(screen.getByRole("radiogroup").hasAttribute("aria-describedby")).toBe(false);
});
