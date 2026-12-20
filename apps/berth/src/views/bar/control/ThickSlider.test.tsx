// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { ThickSlider } from "./ThickSlider";

beforeEach(() => {
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => setTimeout(() => callback(0), 0) as unknown as number);
  vi.stubGlobal("cancelAnimationFrame", (id: number) => clearTimeout(id));
  vi.useFakeTimers();
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const slider = () => screen.getByRole<HTMLInputElement>("slider", { name: "Son" });

test("a held slider keeps its own value while a snapshot arrives", () => {
  const onInput = vi.fn();
  const { rerender } = render(<ThickSlider label="Son" value={20} disabled={false} icon={null} onInput={onInput} />);
  fireEvent.pointerDown(slider(), { pointerId: 1 });
  fireEvent.change(slider(), { target: { value: "40" } });
  rerender(<ThickSlider label="Son" value={70} disabled={false} icon={null} onInput={onInput} />);
  expect(slider().value).toBe("40");
  fireEvent.pointerUp(slider(), { pointerId: 1 });
  expect(onInput).toHaveBeenCalledWith(40);
});

test("after release the user's value stays until the snapshot moves", () => {
  const { rerender } = render(<ThickSlider label="Son" value={20} disabled={false} icon={null} onInput={() => undefined} />);
  fireEvent.pointerDown(slider(), { pointerId: 1 });
  fireEvent.change(slider(), { target: { value: "40" } });
  fireEvent.pointerUp(slider(), { pointerId: 1 });
  expect(slider().value).toBe("40");
  rerender(<ThickSlider label="Son" value={39} disabled={false} icon={null} onInput={() => undefined} />);
  expect(slider().value).toBe("39");
});

test("after release a snapshot still on its way to the user's value does not pull the thumb back", () => {
  const { rerender } = render(<ThickSlider label="Son" value={20} disabled={false} icon={null} onInput={() => undefined} />);
  fireEvent.pointerDown(slider(), { pointerId: 1 });
  fireEvent.change(slider(), { target: { value: "60" } });
  fireEvent.pointerUp(slider(), { pointerId: 1 });
  rerender(<ThickSlider label="Son" value={50} disabled={false} icon={null} onInput={() => undefined} />);
  expect(slider().value).toBe("60");
  rerender(<ThickSlider label="Son" value={60} disabled={false} icon={null} onInput={() => undefined} />);
  expect(slider().value).toBe("60");
  rerender(<ThickSlider label="Son" value={45} disabled={false} icon={null} onInput={() => undefined} />);
  expect(slider().value).toBe("45");
});

test("after release a snapshot that never reaches the user's value wins after 1 s", () => {
  const { rerender } = render(<ThickSlider label="Son" value={20} disabled={false} icon={null} onInput={() => undefined} />);
  fireEvent.pointerDown(slider(), { pointerId: 1 });
  fireEvent.change(slider(), { target: { value: "60" } });
  fireEvent.pointerUp(slider(), { pointerId: 1 });
  rerender(<ThickSlider label="Son" value={50} disabled={false} icon={null} onInput={() => undefined} />);
  act(() => vi.advanceTimersByTime(999));
  expect(slider().value).toBe("60");
  act(() => vi.advanceTimersByTime(1));
  expect(slider().value).toBe("50");
});

test("pressing the pointer captures it, so the release reaches the slider", () => {
  render(<ThickSlider label="Son" value={20} disabled={false} icon={null} onInput={() => undefined} />);
  const capture = vi.fn();
  slider().setPointerCapture = capture;
  fireEvent.pointerDown(slider(), { pointerId: 7 });
  expect(capture).toHaveBeenCalledWith(7);
});

test("after release with no new snapshot, the slider returns to the snapshot after 1 s", () => {
  render(<ThickSlider label="Son" value={20} disabled={false} icon={null} onInput={() => undefined} />);
  fireEvent.keyDown(slider(), { key: "ArrowRight" });
  fireEvent.change(slider(), { target: { value: "21" } });
  fireEvent.keyUp(slider(), { key: "ArrowRight" });
  act(() => vi.advanceTimersByTime(999));
  expect(slider().value).toBe("21");
  act(() => vi.advanceTimersByTime(1));
  expect(slider().value).toBe("20");
});

test("a value still waiting for its frame is sent on unmount", () => {
  const onInput = vi.fn();
  const { unmount } = render(<ThickSlider label="Son" value={20} disabled={false} icon={null} onInput={onInput} />);
  fireEvent.change(slider(), { target: { value: "33" } });
  unmount();
  expect(onInput.mock.calls).toEqual([[33]]);
});

test("inputs are sent at most once per frame, the last one wins", () => {
  const onInput = vi.fn();
  render(<ThickSlider label="Son" value={20} disabled={false} icon={null} onInput={onInput} />);
  fireEvent.keyDown(slider(), { key: "ArrowRight" });
  fireEvent.change(slider(), { target: { value: "21" } });
  fireEvent.change(slider(), { target: { value: "22" } });
  expect(onInput).not.toHaveBeenCalled();
  act(() => vi.runAllTimers());
  expect(onInput.mock.calls).toEqual([[22]]);
});

test("the fill follows the value and the pictogram darkens from 14 %", () => {
  const { container, rerender } = render(<ThickSlider label="Son" value={13} disabled={false} icon={<svg />} onInput={() => undefined} />);
  const track = container.querySelector<HTMLElement>(".berth-cc-slider");
  expect(track?.style.getPropertyValue("--v")).toBe("0.13");
  expect(container.querySelector(".berth-cc-slider-icon")?.getAttribute("data-on-fill")).toBe("false");
  rerender(<ThickSlider label="Son" value={14} disabled={false} icon={<svg />} onInput={() => undefined} />);
  expect(container.querySelector(".berth-cc-slider-icon")?.getAttribute("data-on-fill")).toBe("true");
});

test("a disabled slider sends nothing", () => {
  const onInput = vi.fn();
  render(<ThickSlider label="Son" value={0} disabled icon={null} onInput={onInput} />);
  expect(slider().disabled).toBe(true);
  fireEvent.change(slider(), { target: { value: "50" } });
  act(() => vi.runAllTimers());
  expect(onInput).not.toHaveBeenCalled();
});

test("a held slider says so, so the gauge follows the pointer without delay", () => {
  render(<ThickSlider label="Son" value={20} disabled={false} icon={null} onInput={() => undefined} />);
  const root = () => slider().parentElement;
  expect(root()?.getAttribute("data-held")).toBe("false");
  fireEvent.pointerDown(slider(), { pointerId: 1 });
  expect(root()?.getAttribute("data-held")).toBe("true");
  fireEvent.pointerUp(slider(), { pointerId: 1 });
  expect(root()?.getAttribute("data-held")).toBe("false");
});

test("the first value to land after mount does not ease up from zero", () => {
  const { rerender } = render(<ThickSlider label="Son" value={0} disabled icon={null} onInput={() => undefined} />);
  const root = slider().parentElement as HTMLElement;
  expect(root.getAttribute("data-held")).toBe("true");
  // What the gauge's style says about the transition at the moment `--v` changes.
  const heldAtWrite: (string | null)[] = [];
  const setProperty = CSSStyleDeclaration.prototype.setProperty;
  vi.spyOn(CSSStyleDeclaration.prototype, "setProperty").mockImplementation(function (this: CSSStyleDeclaration, name, value, priority) {
    if (name === "--v") heldAtWrite.push(root.getAttribute("data-held"));
    setProperty.call(this, name, value, priority);
  });
  rerender(<ThickSlider label="Son" value={60} disabled={false} icon={null} onInput={() => undefined} />);
  expect(heldAtWrite).toEqual(["true"]);
  // Once that value has landed, the gauge eases again.
  expect(root.getAttribute("data-held")).toBe("false");
  vi.restoreAllMocks();
});
