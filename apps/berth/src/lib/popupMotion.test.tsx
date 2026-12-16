// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, renderHook, screen } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";

// React only listens for `animationend` where the browser has an AnimationEvent; jsdom has none.
vi.hoisted(() => {
  Object.assign(window, { AnimationEvent: class AnimationEvent extends Event {} });
});

type Handler = (event: { payload: unknown }) => void;
const listeners = new Map<string, Handler>();
const invoke = vi.fn();
/** Each listener's stop, called with its event name. */
const unlisten = vi.fn();
/** What each `listen` waits for before it stands; a test may hold it or make it fail. */
let gate: Promise<void> = Promise.resolve();

vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (name: string, handler: Handler) => {
    listeners.set(name, handler);
    return gate.then(() => () => unlisten(name));
  },
}));

import { cardOrigin, OUT_FALLBACK_MS, POPUP_OUT_EVENT, POPUP_SHOWN_EVENT, usePopupMotion } from "./popupMotion";

beforeEach(() => {
  listeners.clear();
  unlisten.mockReset();
  gate = Promise.resolve();
  invoke.mockReset();
  invoke.mockResolvedValue(undefined);
  delete document.documentElement.dataset.motion;
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const emit = (name: string, payload: unknown) => act(() => listeners.get(name)?.({ payload }));
const sent = () => invoke.mock.calls.filter((call) => call[0] === "popup_out_done");

/** A card with the hook's frame props, in a 400 x 300 box at left 8, top 4. */
function Card({ from = "pop" }: { from?: "pop" | "rise" }) {
  const card = useRef<HTMLDivElement>(null);
  const motion = usePopupMotion(from, card);
  return (
    <div>
      <div ref={card} data-testid="card" data-listening={motion.listening} {...motion.frameProps} />
      <button onClick={motion.leave}>leave</button>
      <button onClick={motion.reset}>reset</button>
    </div>
  );
}
/** jsdom has no AnimationEvent: an `animationend` carrying the name. */
const animationEnd = (name: string) => {
  const event = new Event("animationend", { bubbles: true });
  Object.defineProperty(event, "animationName", { value: name });
  act(() => void card().dispatchEvent(event));
};
const card = () => screen.getByTestId("card");
/** jsdom lays nothing out: give the card a box. */
const stubBox = (el: HTMLElement, width: number, height: number) => {
  Object.defineProperty(el, "offsetWidth", { value: width, configurable: true });
  Object.defineProperty(el, "offsetHeight", { value: height, configurable: true });
};
const mounted = async () => {
  render(<Card />);
  await act(async () => {});
};

test("cardOrigin turns the anchor into card px", () => {
  const box = { left: 8, top: 4, width: 400, height: 300 };
  expect(cardOrigin({ x: 150, y: 30 }, 1.5, { ...box, left: 8, top: 0 })).toEqual({ x: 92, y: 20 });
  expect(cardOrigin({ x: 9000, y: -50 }, 1, box)).toEqual({ x: 400, y: 0 });
});

test("the phase starts before and goes in when Rust says the window is shown", async () => {
  await mounted();
  stubBox(card(), 400, 300);
  expect(card().dataset.popupPhase).toBe("before");
  expect(card().dataset.popupFrom).toBe("pop");
  emit(POPUP_SHOWN_EVENT, { x: 30, y: 12 });
  expect(card().dataset.popupPhase).toBe("in");
  expect(card().style.getPropertyValue("--popup-ox")).toBe("30px");
  expect(card().style.getPropertyValue("--popup-oy")).toBe("12px");
});

test("Rust's leave plays the exit, and its end sends the token once", async () => {
  await mounted();
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  emit(POPUP_OUT_EVENT, 7);
  expect(card().dataset.popupPhase).toBe("out");
  animationEnd("berth-pop-out");
  expect(card().dataset.popupPhase).toBe("before");
  expect(sent()).toEqual([["popup_out_done", { token: 7 }]]);
  animationEnd("berth-pop-out");
  expect(sent()).toHaveLength(1);
});

test("an exit ended before its token sends it when the token comes", async () => {
  await mounted();
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  fireEvent.click(screen.getByText("leave"));
  expect(card().dataset.popupPhase).toBe("out");
  animationEnd("berth-fade-out");
  expect(sent()).toHaveLength(0);
  emit(POPUP_OUT_EVENT, 9);
  expect(sent()).toEqual([["popup_out_done", { token: 9 }]]);
  expect(card().dataset.popupPhase).toBe("before");
});

test("an unrelated animation end does not end the exit", async () => {
  await mounted();
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  emit(POPUP_OUT_EVENT, 7);
  animationEnd("berth-day-in");
  expect(card().dataset.popupPhase).toBe("out");
  expect(sent()).toHaveLength(0);
});

test("a leaving popup is hidden from assistive technology", async () => {
  await mounted();
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  expect(card().getAttribute("aria-hidden")).toBeNull();
  emit(POPUP_OUT_EVENT, 1);
  expect(card().getAttribute("aria-hidden")).toBe("true");
  expect(card().hasAttribute("inert")).toBe(true);
});

test("under none leave goes straight to before", async () => {
  document.documentElement.dataset.motion = "none";
  await mounted();
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  fireEvent.click(screen.getByText("leave"));
  expect(card().dataset.popupPhase).toBe("before");
});

test("reset goes back to before", async () => {
  await mounted();
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  fireEvent.click(screen.getByText("reset"));
  expect(card().dataset.popupPhase).toBe("before");
});

test("listening is true once both listeners stand", async () => {
  const { result } = renderHook(() => usePopupMotion("rise", { current: null }));
  expect(result.current.listening).toBe(false);
  await act(async () => {});
  expect(result.current.listening).toBe(true);
  expect(listeners.has(POPUP_SHOWN_EVENT) && listeners.has(POPUP_OUT_EVENT)).toBe(true);
});

test("the fallback ends an exit without animationend", async () => {
  vi.useFakeTimers();
  await mounted();
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  emit(POPUP_OUT_EVENT, 4);
  act(() => void vi.advanceTimersByTime(OUT_FALLBACK_MS - 1));
  expect(card().dataset.popupPhase).toBe("out");
  act(() => void vi.advanceTimersByTime(1));
  expect(card().dataset.popupPhase).toBe("before");
  expect(sent()).toEqual([["popup_out_done", { token: 4 }]]);
});

test("unmounting stops both listeners", async () => {
  const { unmount } = render(<Card />);
  await act(async () => {});
  unmount();
  expect(unlisten.mock.calls.map(([name]) => name as string).sort()).toEqual([POPUP_OUT_EVENT, POPUP_SHOWN_EVENT]);
});

test("a listener that stands only after the unmount is stopped at once", async () => {
  let stand: () => void = () => undefined;
  gate = new Promise((resolve) => (stand = resolve));
  const { unmount } = render(<Card />);
  unmount();
  expect(unlisten).not.toHaveBeenCalled();
  await act(async () => stand());
  expect(unlisten.mock.calls.map(([name]) => name as string).sort()).toEqual([POPUP_OUT_EVENT, POPUP_SHOWN_EVENT]);
});

test("a listener that cannot stand is logged, not thrown", async () => {
  const error = vi.spyOn(console, "error").mockImplementation(() => undefined);
  gate = Promise.reject(new Error("no ipc"));
  render(<Card />);
  await act(async () => {});
  expect(error).toHaveBeenCalledWith("popup motion: listen failed", expect.any(Error));
  expect(card().dataset.listening).toBe("false");
  error.mockRestore();
});

test("a show during the exit clears its fallback and sends nothing late", async () => {
  vi.useFakeTimers();
  await mounted();
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  emit(POPUP_OUT_EVENT, 4);
  act(() => void vi.advanceTimersByTime(OUT_FALLBACK_MS / 2));
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  expect(card().dataset.popupPhase).toBe("in");
  act(() => void vi.advanceTimersByTime(OUT_FALLBACK_MS * 2));
  expect(card().dataset.popupPhase).toBe("in");
  expect(sent()).toEqual([]);
});

test("a stale token is never sent: out 7, shown, out 8 sends only 8", async () => {
  vi.useFakeTimers();
  await mounted();
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  emit(POPUP_OUT_EVENT, 7);
  emit(POPUP_SHOWN_EVENT, { x: 0, y: 0 });
  emit(POPUP_OUT_EVENT, 8);
  animationEnd("berth-sink-out");
  act(() => void vi.advanceTimersByTime(OUT_FALLBACK_MS * 2));
  expect(sent()).toEqual([["popup_out_done", { token: 8 }]]);
});
