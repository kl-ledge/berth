/**
 * Where a view is between its loading and its error card. A frame stays in the page, hidden,
 * until its process is known to answer or to be gone: WebView2 finds a stuck process by its
 * frame, and a new frame of the same widget would start in it.
 */
export interface FrameLife {
  /** Counts the frames mounted so far; each is a new one. */
  attempt: number;
  /**
   * `live`: the view is shown. `failed`: it said so, and is asked whether it still answers.
   * `stopping`: it is stuck, its process is being ended. `ended`: its frame is gone.
   */
  phase: "live" | "failed" | "stopping" | "ended";
  /** Whether a new frame was asked for while the old one had yet to end. */
  again: boolean;
}

/**
 * What happens to a view: it `failed`, `answered` a ping, got `stuck`; its process was
 * `stopped`; the person or a new revision asks to `reload` it.
 */
export type FrameEvent = "failed" | "answered" | "stuck" | "stopped" | "reload";

/** A first frame. */
export const FIRST_LIFE: FrameLife = { attempt: 0, phase: "live", again: false };

const fresh = (life: FrameLife): FrameLife => ({ attempt: life.attempt + 1, phase: "live", again: false });

/** The frame may go: a new one takes its place only if it was asked for. */
const end = (life: FrameLife): FrameLife => (life.again ? fresh(life) : { ...life, phase: "ended" });

/**
 * The life of a view after `event`. Nothing but `reload` ever leads to a new frame.
 * @param life - The life so far.
 * @param event - What happened.
 * @returns The next life; the same one when `event` changes nothing.
 */
export function nextLife(life: FrameLife, event: FrameEvent): FrameLife {
  switch (event) {
    case "failed":
      return life.phase === "live" ? { ...life, phase: "failed" } : life;
    case "answered":
      return life.phase === "failed" ? end(life) : life;
    case "stuck":
      return life.phase === "live" || life.phase === "failed" ? { ...life, phase: "stopping" } : life;
    case "stopped":
      return life.phase === "stopping" ? end(life) : life;
    case "reload":
      return life.phase === "live" || life.phase === "ended" ? fresh(life) : { ...life, again: true };
  }
}
