/**
 * Where a view is between its loading and its error card. A frame stays in the page, hidden,
 * until its process is known to answer or to be gone: WebView2 finds a stuck process by its
 * frame, and a new frame of the same widget would start in it.
 */
export interface FrameLife {
  /** Counts the frames mounted so far; each is a new one. */
  attempt: number;
  /**
   * `live`: the view is shown. `checking`: shown too, while it is asked whether it answers,
   * before a new one replaces it. `failed`: it said so, or its folder is in error; the card
   * hides it while it is asked the same. `stopping`: it is stuck, its process is being ended.
   * `ended`: its frame is gone.
   */
  phase: "live" | "checking" | "failed" | "stopping" | "ended";
  /** Whether a new frame was asked for while the old one had yet to end. */
  again: boolean;
}

/**
 * What happens to a view: it `failed`, `answered` a ping sent since its phase began, got
 * `stuck` (or never loaded); its process was `stopped`; the person or a new revision asks to `reload` it; its
 * folder is in error, so it has to `drop`; its process is known to be `dead`, ended by someone else.
 * In a preview, it `stole` the focus.
 */
export type FrameEvent = "failed" | "answered" | "stuck" | "stopped" | "reload" | "drop" | "dead" | "stole";

/**
 * The life of a tile that opens.
 * @param broken - Whether the widget's folder is in error: there is no frame then.
 * @returns The first life.
 */
export function firstLife(broken: boolean): FrameLife {
  return { attempt: 0, phase: broken ? "ended" : "live", again: false };
}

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
      return life.phase === "failed" || life.phase === "checking" ? end(life) : life;
    case "stuck":
      return life.phase === "stopping" || life.phase === "ended" ? life : { ...life, phase: "stopping" };
    case "stopped":
      return life.phase === "stopping" ? end(life) : life;
    case "reload":
      if (life.phase === "ended") return fresh(life);
      return { ...life, phase: life.phase === "live" ? "checking" : life.phase, again: true };
    case "dead":
      // Nothing to ask it, nor to end.
      return life.phase === "stopping" || life.phase === "ended" ? life : end(life);
    case "stole":
      if (life.phase === "live" || life.phase === "checking") return { ...life, phase: "failed" };
      // Already let go, it may keep its answer back and steal key after key meanwhile.
      return life.phase === "failed" ? { ...life, phase: "stopping" } : life;
    case "drop":
      return { ...life, phase: life.phase === "live" || life.phase === "checking" ? "failed" : life.phase, again: false };
  }
}
