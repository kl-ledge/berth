import type { ReactNode } from "react";
import { plainName } from "../../lib/plainName";

/** Props of {@link ExternalMessage}. */
export interface ExternalMessageProps {
  /** The first line: the widget, or what became of it. */
  name: string;
  /** The line that says more. */
  text: ReactNode;
  /** The button's label. */
  action: string;
  /** Whether the button is shown but cannot be used. */
  disabled?: boolean;
  /** What the button does. */
  onAction: () => void;
}

/**
 * What a tile says in place of its widget, with the one thing to do about it. Goes in a `Tile`.
 * @param props - The two lines and the button.
 * @returns The content of the card.
 */
export function ExternalMessage({ name, text, action, disabled = false, onAction }: ExternalMessageProps) {
  return (
    <div className="berth-tile-message">
      <strong dir="auto">{plainName(name)}</strong>
      <p>{text}</p>
      <button type="button" className="berth-button" aria-disabled={disabled} onClick={() => !disabled && onAction()}>
        {action}
      </button>
    </div>
  );
}
