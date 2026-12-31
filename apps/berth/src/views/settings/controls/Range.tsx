import { useEffect, useId, useRef, useState, type CSSProperties } from "react";

/** Delay after the last keyboard step before the value is sent. */
const KEY_DEBOUNCE_MS = 150;

/** The decimals `n` is written with. */
function decimalsOf(n: number): number {
  const [digits = "", power = "0"] = String(n).split("e");
  return Math.max(0, (digits.split(".")[1]?.length ?? 0) - Number(power));
}

/** The step of the slider nearest to `value`, free of the noise of binary fractions. */
function onStep(value: number, { min, max, step }: Pick<RangeProps, "min" | "max" | "step">): number {
  const near = min + Math.round((value - min) / step) * step;
  return Math.min(max, Math.max(min, Number(near.toFixed(Math.min(100, Math.max(decimalsOf(min), decimalsOf(step)))))));
}

/** What a {@link Range} row shows and does. */
export interface RangeProps {
  /** The row's text, also the slider's accessible name. */
  label: string;
  /** A line under the label, if any. */
  description?: string | undefined;
  /** The value of the snapshot. Between two steps, it shows as it is until the user moves the slider. */
  value: number;
  min: number;
  max: number;
  step: number;
  /** Unit shown after the value, such as `%`; empty for none. */
  unit: string;
  /** Words for a value, shown and read out instead of the number and its unit. */
  format?: (value: number) => string;
  /** Greys the slider out; its value stays. */
  disabled?: boolean;
  /** What the slider's two ends mean, shown under it. */
  ends?: readonly [string, string];
  /** Called with a value the user settled on. */
  onCommit: (value: number) => void;
}

/**
 * A settings row with the mockup's thin slider (`.rg`) and its value. The value
 * follows the pointer live but is committed once, when the drag ends; keyboard
 * steps are committed 150 ms after the last one. Every commit may move many
 * windows, so one is never sent per pixel. Follows the snapshot otherwise.
 * @param props - See {@link RangeProps}.
 */
export function Range({ label, description, value, min, max, step, unit, format, disabled, ends, onCommit }: RangeProps) {
  const labelId = useId();
  const descriptionId = useId();
  const [shown, setShown] = useState(value);
  const latest = useRef(value);
  const sent = useRef(value);
  const dragging = useRef(false);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const commitRef = useRef(onCommit);
  commitRef.current = onCommit;

  const commit = () => {
    clearTimeout(timer.current);
    timer.current = undefined;
    if (latest.current === sent.current) return;
    sent.current = latest.current;
    commitRef.current(latest.current);
  };

  useEffect(() => {
    sent.current = value;
    if (dragging.current || timer.current !== undefined) return;
    latest.current = value;
    setShown(value);
  }, [value]);

  const release = useRef<(() => void) | undefined>(undefined);

  // A value still waiting when the page closes is sent, not lost.
  useEffect(
    () => () => {
      release.current?.();
      if (timer.current !== undefined) commit();
    },
    [],
  );

  const onPointerDown = () => {
    dragging.current = true;
    clearTimeout(timer.current);
    timer.current = undefined;
    const end = () => {
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
      release.current = undefined;
      dragging.current = false;
      commit();
    };
    // The pointer may be released outside the slider.
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
    release.current = end;
  };

  const onChange = (moved: number) => {
    const next = onStep(moved, { min, max, step });
    latest.current = next;
    setShown(next);
    if (dragging.current) return;
    clearTimeout(timer.current);
    timer.current = setTimeout(commit, KEY_DEBOUNCE_MS);
  };

  const thumb = onStep(shown, { min, max, step });
  const fill = { "--p": `${((thumb - min) / (max - min)) * 100}%` } as CSSProperties;
  const text = format ? format(shown) : `${String(shown).replace(".", ",")} ${unit}`.trimEnd();
  return (
    <label className="berth-row berth-range-row">
      <span className="berth-range-head">
        <span>
          <span id={labelId}>{label}</span>
          {description && (
            <span id={descriptionId} className="berth-row-desc">
              {description}
            </span>
          )}
        </span>
        <span className="berth-range-value">{text}</span>
      </span>
      <input
        className="berth-rg"
        type="range"
        min={min}
        max={max}
        step={step}
        value={thumb}
        aria-labelledby={labelId}
        aria-describedby={description ? descriptionId : undefined}
        aria-valuetext={text}
        disabled={disabled}
        style={fill}
        onPointerDown={onPointerDown}
        onChange={(event) => onChange(Number(event.target.value))}
      />
      {ends && (
        <span className="berth-range-ends" aria-hidden="true">
          <span>{ends[0]}</span>
          <span>{ends[1]}</span>
        </span>
      )}
    </label>
  );
}
