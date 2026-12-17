import { useEffect, useRef, useState, type ChangeEvent, type CSSProperties, type KeyboardEvent, type PointerEvent, type ReactNode } from "react";
import "./slider.css";

/** The value from which the coral fill reaches under the pictogram, from the mockup (`volIco`). */
const ICON_ON_FILL = 14;

/**
 * How long a released slider keeps the user's value while the snapshot has not reached it:
 * a write Windows refused never lands, and the slider must come back to the truth.
 */
const SETTLE_MS = 1000;

/**
 * How far a new snapshot may sit from the user's value and still count as having reached
 * it: DDC/CI stores raw values in the screen's own scale, so a percentage can come back
 * rounded by one.
 */
const REACHED = 1;

/** Keys that move a range input; holding one is a drag from the keyboard. */
const MOVE_KEYS = new Set(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End"]);

/** A value the user is setting, and the snapshot value it was set against. */
interface Local {
  value: number;
  base: number;
}

/**
 * Whether the snapshot `value` is Rust's answer to the user's `local` value: equal, or a
 * new snapshot within the rounding of DDC/CI. The snapshot it was set against does not
 * count, so one arrow step is not undone by the value it started from.
 */
function reached(local: Local, value: number): boolean {
  return value === local.value || (value !== local.base && Math.abs(value - local.value) <= REACHED);
}

/** What a {@link ThickSlider} needs. */
export interface ThickSliderProps {
  /** The accessible name, when no visible label names it. */
  label?: string;
  /** The id of the visible label that names it. */
  labelId?: string;
  /** The id of a line that describes its state, such as « Lecture… ». */
  describedBy?: string | undefined;
  /** The value from the snapshot, 0 to 100. */
  value: number;
  /** Greys it out; it then sends nothing. */
  disabled: boolean;
  /** The 16 px pictogram at its left end; decorative. */
  icon: ReactNode;
  /** Receives each new value, at most once per frame. */
  onInput: (value: number) => void;
}

/**
 * The control center's 28 px slider: a native range input 0 to 100 drawn over a coral
 * fill that ends under the centre of its thumb. While the pointer or a key holds it, it
 * shows the user's value, not the snapshot's, so a snapshot sent mid-drag does not pull it
 * back. Once released, or when set without holding it (an assistive technology), it keeps
 * the user's value until the snapshot reaches it, or for one second if it does not (a
 * refused write), so neither a snapshot from an earlier value of the drag nor Rust's delay
 * makes the thumb jump back. It says `data-held` while held, and until its first value
 * has landed, so the gauge follows at once instead of easing from zero. Values go out at most once per frame; the last one is flushed
 * on release and on unmount.
 * @param props - See {@link ThickSliderProps}.
 * @returns The slider.
 */
export function ThickSlider({ label, labelId, describedBy, value, disabled, icon, onInput }: ThickSliderProps) {
  const [local, setLocal] = useState<Local | null>(null);
  const [held, setHeld] = useState(false);
  // False until the first real value has landed: a snapshot not yet in, or a disabled
  // slider, shows 0, and the value that follows must not ease up from it. The flip comes
  // in an effect, after the commit that carries that value.
  const [primed, setPrimed] = useState(false);
  useEffect(() => setPrimed(!disabled), [disabled]);
  const pending = useRef<number | null>(null);
  const frame = useRef(0);
  // The latest callback, for a frame scheduled by an earlier render.
  const send = useRef(onInput);
  useEffect(() => {
    send.current = onInput;
  }, [onInput]);

  const flush = () => {
    cancelAnimationFrame(frame.current);
    frame.current = 0;
    if (pending.current === null) return;
    const next = pending.current;
    pending.current = null;
    send.current(next);
  };
  // A value still waiting for its frame is sent, not lost, when the panel closes.
  useEffect(() => () => flush(), []);

  // Released, the user's value lasts until the snapshot reaches it or SETTLE_MS pass: the
  // brightness thread publishes a reading after each write of the drag, so snapshots of
  // older values can still arrive after the release.
  if (local && !held && reached(local, value)) setLocal(null);
  const settling = local !== null && !held;
  useEffect(() => {
    if (!settling) return;
    const timer = setTimeout(() => setLocal(null), SETTLE_MS);
    return () => clearTimeout(timer);
  }, [settling, local]);

  const shown = local ? local.value : value;

  const onChange = (event: ChangeEvent<HTMLInputElement>) => {
    if (disabled) return;
    const next = Number(event.target.value);
    setLocal({ value: next, base: value });
    pending.current = next;
    if (frame.current === 0) frame.current = requestAnimationFrame(flush);
  };
  const hold = () => setHeld(true);
  const onPointerDown = (event: PointerEvent<HTMLInputElement>) => {
    // Captured, the release reaches the input even when the pointer leaves the panel
    // mid-drag; jsdom has no pointer capture.
    event.currentTarget.setPointerCapture?.(event.pointerId);
    hold();
  };
  const release = () => {
    flush();
    setHeld(false);
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (MOVE_KEYS.has(event.key)) hold();
  };
  const onKeyUp = (event: KeyboardEvent) => {
    if (MOVE_KEYS.has(event.key)) release();
  };

  return (
    <div className="berth-cc-slider" data-disabled={disabled} data-held={held || !primed} style={{ "--v": shown / 100 } as CSSProperties}>
      <span className="berth-cc-slider-icon" aria-hidden="true" data-on-fill={shown >= ICON_ON_FILL}>
        {icon}
      </span>
      <input
        type="range"
        min={0}
        max={100}
        step={1}
        value={shown}
        disabled={disabled}
        aria-label={labelId ? undefined : label}
        aria-labelledby={labelId}
        aria-describedby={describedBy}
        onChange={onChange}
        onPointerDown={onPointerDown}
        onPointerUp={release}
        onPointerCancel={release}
        onKeyDown={onKeyDown}
        onKeyUp={onKeyUp}
        onBlur={held ? release : undefined}
      />
    </div>
  );
}
