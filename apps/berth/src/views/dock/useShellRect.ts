import { useEffect } from "react";
import { intents, type ReportStamp, type ShellRect } from "../../lib/ipc";
import { send } from "../bar/send";

/** This document's session: a reloaded view draws another, which Rust always hears. */
const SESSION = crypto.randomUUID();
let counted = 0;

/** The stamp of this document's next report. */
function nextStamp(): ReportStamp {
  counted += 1;
  return { session: SESSION, seq: counted };
}

/**
 * Makes a scheduler that measures the shell and reports its rectangle at the next
 * animation frame: however many times it is called within a frame, it measures once, and
 * it reports only a rectangle that differs from the one reported last, with a stamp
 * ({@link ReportStamp}): reports may reach Rust out of order, and Rust keeps the one
 * counted last. The count is the document's, shared by every scheduler.
 * @param measure - Reads the shell's rectangle now.
 * @param report - Sends a changed rectangle and its stamp.
 * @param frame - Runs a callback at the next frame; `requestAnimationFrame` by default.
 * @returns The scheduler: call it whenever the shell may have moved or changed size.
 */
export function shellReporter(
  measure: () => ShellRect,
  report: (rect: ShellRect, stamp: ReportStamp) => void,
  frame: (callback: () => void) => void = (callback) => requestAnimationFrame(callback),
): () => void {
  let pending = false;
  let last: ShellRect | null = null;
  return () => {
    if (pending) return;
    pending = true;
    frame(() => {
      pending = false;
      const rect = measure();
      if (last && sameRect(last, rect)) return;
      last = rect;
      report(rect, nextStamp());
    });
  };
}

function sameRect(a: ShellRect, b: ShellRect): boolean {
  return a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height && a.viewHeight === b.viewHeight;
}

/**
 * Reports the shell's rectangle to Rust (`dock_shell`) under every surface: Rust lets
 * clicks through the window only off that rectangle, and fits the glass plate under it
 * while the acrylic is on. Reports at rest, while icons magnify and while an app is
 * dragged, as the shell changes size, and when the window grows or shrinks around it;
 * at most once per frame, and only on change. Never gated on the surface, so the
 * rectangle Rust holds stays current across a switch between glass and opaque.
 * @param shell - The shell element, `null` until it is drawn.
 */
export function useShellRect(shell: HTMLElement | null): void {
  useEffect(() => {
    if (!shell) return;
    const schedule = shellReporter(
      () => {
        const rect = shell.getBoundingClientRect();
        return { x: rect.left, y: rect.top, width: rect.width, height: rect.height, viewHeight: window.innerHeight };
      },
      (rect, stamp) => send("dock_shell", intents.dockShell(rect, stamp)),
    );
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(schedule);
    observer?.observe(shell);
    window.addEventListener("resize", schedule);
    schedule();
    return () => {
      observer?.disconnect();
      window.removeEventListener("resize", schedule);
    };
  }, [shell]);
}
