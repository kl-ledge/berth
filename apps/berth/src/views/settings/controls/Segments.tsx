import { useId, useRef, type KeyboardEvent } from "react";

/** What a {@link Segments} row shows and does. */
export interface SegmentsProps {
  /** The row's text, also the group's accessible name. */
  label: string;
  /** A line under the label, if any. */
  description?: string | undefined;
  /** The segments, left to right. */
  options: readonly { value: string; label: string }[];
  /** The value of the snapshot. */
  value: string;
  /** Whether the arrow keys only move, and Space or Enter chooses: for a choice that costs something on the way. */
  manual?: boolean;
  /** Called with the value the user chose. */
  onChange: (value: string) => void;
}

/** Where each arrow key goes in the group. */
const MOVES: Readonly<Record<string, number>> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

/**
 * A settings row with a choice of two or three segments: a radio group, so Tab reaches it once
 * and the arrow keys move through it, choosing as they go unless it is `manual`.
 * @param props - See {@link SegmentsProps}.
 */
export function Segments({ label, description, options, value, manual = false, onChange }: SegmentsProps) {
  const id = useId();
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const current = Math.max(
    0,
    options.findIndex((option) => option.value === value),
  );

  // From the segment that has the focus: the snapshot may be a key behind.
  const onKeyDown = (event: KeyboardEvent, from: number) => {
    const move = MOVES[event.key];
    if (move === undefined) return;
    event.preventDefault();
    const to = (from + move + options.length) % options.length;
    const next = options[to];
    if (!next) return;
    buttons.current[to]?.focus();
    if (!manual) onChange(next.value);
  };

  return (
    <div className="berth-row berth-seg-row">
      <span>
        <span id={`${id}-label`} className="berth-row-label">
          {label}
        </span>
        {description && (
          <span id={`${id}-help`} className="berth-row-desc">
            {description}
          </span>
        )}
      </span>
      <div className="berth-seg" role="radiogroup" aria-labelledby={`${id}-label`} aria-describedby={description ? `${id}-help` : undefined}>
        {options.map((option, index) => (
          <button
            key={option.value}
            ref={(button) => {
              buttons.current[index] = button;
            }}
            type="button"
            role="radio"
            aria-checked={option.value === value}
            tabIndex={index === current ? 0 : -1}
            onClick={() => option.value !== value && onChange(option.value)}
            onKeyDown={(event) => onKeyDown(event, index)}
          >
            {option.label}
          </button>
        ))}
      </div>
    </div>
  );
}
