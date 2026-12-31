import { useId } from "react";

/** What a {@link Switch} row shows and does. */
export interface SwitchProps {
  /** The row's text, also the switch's accessible name unless `name` is given. */
  label: string;
  /** The switch's accessible name, when the row's text alone would not say what it does. */
  name?: string;
  /** A line under the label, if any. */
  description?: string | undefined;
  /** The id of a line elsewhere on the page that also describes the switch, if any. */
  describedBy?: string | undefined;
  /** Whether the switch is on; it shows the snapshot, never its own state. */
  checked: boolean;
  /** Called with the wanted state when the switch is flipped. */
  onChange: (on: boolean) => void;
}

/**
 * A settings row with a 36 × 20 switch (`role="switch"`), as in the mockup.
 * @param props - See {@link SwitchProps}.
 */
export function Switch({ label, name = label, description, describedBy, checked, onChange }: SwitchProps) {
  const descriptionId = useId();
  const describers = [description ? descriptionId : undefined, describedBy].filter(Boolean).join(" ");
  return (
    <div className="berth-row berth-switch-row">
      <span>
        <span className="berth-row-label">{label}</span>
        {description && (
          <span id={descriptionId} className="berth-row-desc">
            {description}
          </span>
        )}
      </span>
      <SwitchButton label={name} describedBy={describers || undefined} checked={checked} onChange={onChange} />
    </div>
  );
}

/** What a bare {@link SwitchButton} shows and does. */
export interface SwitchButtonProps {
  /** The switch's accessible name. */
  label: string;
  /** The id(s) of the line(s) that describe the switch, if any. */
  describedBy?: string | undefined;
  /** Whether the switch is on; it shows the snapshot, never its own state. */
  checked: boolean;
  /** Called with the wanted state when the switch is flipped. */
  onChange: (on: boolean) => void;
}

/**
 * The bare 36 × 20 switch (`role="switch"`), for rows that lay out their own text.
 * @param props - See {@link SwitchButtonProps}.
 */
export function SwitchButton({ label, describedBy, checked, onChange }: SwitchButtonProps) {
  return (
    <button
      type="button"
      role="switch"
      className="berth-switch"
      aria-checked={checked}
      aria-label={label}
      aria-describedby={describedBy}
      onClick={() => onChange(!checked)}
    >
      <span aria-hidden="true" />
    </button>
  );
}
