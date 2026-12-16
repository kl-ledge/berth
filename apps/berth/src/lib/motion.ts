import { useLayoutEffect } from "react";
import type { Motion } from "./snapshot";

/** What the stylesheets key off: `full` moves and fades, `reduced` only fades, `none` is instant. */
export type MotionLevel = "full" | "reduced" | "none";

/**
 * Puts how much the window moves on the document root as `data-motion`, where the CSS keys
 * off it: movement only under `full`, fades and colour changes under `full` and `reduced`,
 * nothing under `none`. « Comme Windows » (or no value yet) resolves from
 * `prefers-reduced-motion` and follows it as it changes; the other two hold.
 * @param choice - The Motion setting from the snapshot, or `undefined` until the first one.
 * @returns A function that stops following the system (a no-op for a held level).
 */
export function applyMotion(choice: Motion | undefined): () => void {
  const root = document.documentElement;
  if (choice === "reduced" || choice === "none") {
    root.dataset.motion = choice;
    return () => {};
  }
  const query = window.matchMedia("(prefers-reduced-motion: reduce)");
  const apply = () => {
    root.dataset.motion = query.matches ? "reduced" : "full";
  };
  apply();
  query.addEventListener("change", apply);
  return () => query.removeEventListener("change", apply);
}

/**
 * Keeps the window's root at the motion level the setting asks for, before the paint like
 * the theme, so that a window never shows one frame that moves when it should not.
 * @param choice - The Motion setting from the snapshot, or `undefined` until the first one.
 */
export function useRootMotion(choice: Motion | undefined): void {
  useLayoutEffect(() => applyMotion(choice), [choice]);
}

/**
 * The level the window's root carries now (`data-motion`), for code that moves elements
 * itself; without the attribute no motion rule applies, so it reads as `none`.
 * @returns The current level.
 */
export function motionLevel(): MotionLevel {
  const level = document.documentElement.dataset.motion;
  return level === "full" || level === "reduced" ? level : "none";
}
