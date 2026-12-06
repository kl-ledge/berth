import { useId } from "react";

/** What a {@link Switch} row shows and does. */
export interface SwitchProps {
  /** The row's text, also the switch's accessible name. */
  label: string;
  /** A line under the label, if any. */
  description?: string;
  /** Whether the switch is on; it shows the snapshot, never its own state. */
  checked: boolean;
  /** Called with the wanted state when the switch is flipped. */
  onChange: (on: boolean) => void;
}

/**
 * A settings row with a 36 × 20 switch (`role="switch"`), as in the mockup.
 * @param props - See {@link SwitchProps}.
 */
export function Switch({ label, description, checked, onChange }: SwitchProps) {
  const describedBy = useId();
  return (
    <div className="berth-row berth-switch-row">
      <span>
        <span className="berth-row-label">{label}</span>
        {description && (
          <span id={describedBy} className="berth-row-desc">
            {description}
          </span>
        )}
      </span>
      <button
        type="button"
        role="switch"
        className="berth-switch"
        aria-checked={checked}
        aria-label={label}
        aria-describedby={description ? describedBy : undefined}
        onClick={() => onChange(!checked)}
      >
        <span aria-hidden="true" />
      </button>
    </div>
  );
}
