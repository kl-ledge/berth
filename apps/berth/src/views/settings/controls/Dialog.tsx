import { useId, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { createPortal } from "react-dom";

/** One button of a {@link Dialog}. */
export interface DialogAction {
  /** The button's text. */
  label: string;
  /** Whether it is the accented one. */
  main?: boolean;
  /** What it does. The dialog closes after it: once the promise settles, if it returns one. */
  onClick?: () => void | Promise<void>;
}

const FOCUSABLE = ["button", "input", "select", "textarea", "[href]", '[tabindex]:not([tabindex="-1"])']
  .map((selector) => `${selector}:not(:disabled)`)
  .join(", ");

/**
 * A modal dialog over the whole settings window. It takes the focus on its first button,
 * keeps Tab inside, closes on Escape and on any of its buttons, and gives the focus back.
 * While a button's action runs it stays open, its buttons disabled but still focusable:
 * the focus would leave the dialog otherwise, and Escape and Tab with it.
 * @param props - `title`, the body (`children`), the buttons (`actions`, left to right) and `onClose`, which must unmount it.
 */
export function Dialog({
  title,
  children,
  actions,
  onClose,
}: {
  title: string;
  children?: ReactNode;
  actions: readonly DialogAction[];
  onClose: () => void;
}) {
  const titleId = useId();
  const box = useRef<HTMLDivElement>(null);
  const [running, setRunning] = useState(false);

  useLayoutEffect(() => {
    const back = document.activeElement;
    box.current?.querySelector<HTMLElement>(".berth-dlg-btns button")?.focus();
    return () => {
      if (back instanceof HTMLElement && back.isConnected) back.focus();
    };
  }, []);

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      event.preventDefault();
      if (!running) onClose();
      return;
    }
    if (event.key !== "Tab") return;
    event.preventDefault();
    const stops = [...(box.current?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [])];
    const at = stops.indexOf(document.activeElement as HTMLElement);
    const from = at === -1 && event.shiftKey ? 0 : at;
    stops[(from + (event.shiftKey ? -1 : 1) + stops.length) % stops.length]?.focus();
  };

  const act = (action: DialogAction) => {
    if (running) return;
    const result = action.onClick?.();
    if (!result) return onClose();
    setRunning(true);
    void result.finally(onClose);
  };

  return createPortal(
    // A press beside the box would leave the focus, and Escape and Tab with it.
    <div className="berth-veil" onKeyDown={onKeyDown} onMouseDown={(event) => event.target === event.currentTarget && event.preventDefault()}>
      <div ref={box} className="berth-dlg" role="dialog" aria-modal="true" aria-labelledby={titleId} tabIndex={-1}>
        <h2 id={titleId}>{title}</h2>
        {children}
        <div className="berth-dlg-btns">
          {actions.map((action) => (
            <button
              key={action.label}
              type="button"
              className={action.main ? "berth-accent-button" : "berth-button"}
              aria-disabled={running}
              onClick={() => act(action)}
            >
              {action.label}
            </button>
          ))}
        </div>
      </div>
    </div>,
    document.querySelector(".berth-settings") ?? document.body,
  );
}
