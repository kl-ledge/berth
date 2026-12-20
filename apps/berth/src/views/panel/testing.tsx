import { act, render, waitFor } from "@testing-library/react";
import { expect } from "vitest";
import type { PanelTarget } from "../../lib/snapshot";
import { MONITOR, settle } from "../bar/testing";
import { PanelWindow, type PanelOpening } from "./PanelWindow";

/** A payload handler of a mocked Tauri listener. */
export type Handler = (event: { payload: unknown }) => void;

/**
 * The global listeners of the panel view (snapshot, openings), by event name; the test
 * file's mock of `@tauri-apps/api/event` fills it.
 */
export const listeners = new Map<string, Handler>();

/** The count of the latest opening handed to the view. */
let count = 0;

/**
 * An opening of `target` on {@link MONITOR}, numbered after the previous one.
 * @param target - What to draw.
 * @param focusFirst - Whether the first item takes the focus (keyboard opening).
 * @returns The opening, as Rust sends it.
 */
export function openingOf(target: PanelTarget, focusFirst = false): PanelOpening {
  count += 1;
  return { target, monitor: MONITOR, anchorX: 8, count, focusFirst };
}

/**
 * Renders the panel window on its first opening, `target`, and waits for its card and
 * the effects it starts.
 * @param target - What the first opening draws.
 * @param focusFirst - Whether the first item takes the focus.
 * @returns The render result and the opening.
 */
export async function renderPanel(target: PanelTarget, focusFirst = false) {
  const opening = openingOf(target, focusFirst);
  const view = render(<PanelWindow opening={opening} />);
  await waitFor(() => expect(document.querySelector(".berth-panel")).not.toBeNull());
  await settle();
  return { ...view, opening };
}

/**
 * Sends the view a later opening of `target`, as Rust does over `berth://panel`.
 * @param target - What to draw.
 * @param focusFirst - Whether the first item takes the focus.
 * @returns The opening.
 */
export function reopen(target: PanelTarget, focusFirst = false): PanelOpening {
  const opening = openingOf(target, focusFirst);
  act(() => listeners.get("berth://panel")?.({ payload: opening }));
  return opening;
}

/**
 * Publishes `snapshot` to the view, as Rust does after a change.
 * @param snapshot - The snapshot.
 */
export function publish(snapshot: unknown): void {
  act(() => listeners.get("berth://snapshot")?.({ payload: snapshot }));
}

/**
 * Stubs every element's measured box at `width` × `height`, for the card the view
 * measures; returns the function that puts the real one back.
 * @param width - The card's width.
 * @param height - The card's height.
 * @returns The restore function.
 */
export function stubCardSize(width: number, height: number): () => void {
  const real = HTMLElement.prototype.getBoundingClientRect;
  HTMLElement.prototype.getBoundingClientRect = () => ({
    x: 0,
    y: 0,
    left: 0,
    top: 0,
    right: width,
    bottom: height,
    width,
    height,
    toJSON: () => ({}),
  });
  return () => {
    HTMLElement.prototype.getBoundingClientRect = real;
  };
}

/**
 * Fires `animationend` for `name` on `element`, as the browser does when a CSS animation
 * ends; jsdom runs no animation.
 * @param element - Where the animation ran.
 * @param name - The keyframes' name.
 */
export function animationEnd(element: Element, name: string): void {
  const event = new Event("animationend", { bubbles: true });
  Object.defineProperty(event, "animationName", { value: name });
  act(() => void element.dispatchEvent(event));
}
