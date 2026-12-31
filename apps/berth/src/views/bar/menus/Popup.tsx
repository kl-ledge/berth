import { useEffect, useLayoutEffect, useRef, type KeyboardEvent, type ReactNode } from "react";
import "../../menu/menu.css";

/** The items the arrows stop on, top to bottom; disabled ones too, as the ARIA menu pattern wants. */
function stops(menu: HTMLElement): HTMLElement[] {
  return Array.from(menu.querySelectorAll<HTMLElement>('[role^="menuitem"]'));
}

/** The item `step` places after `from` in `list`, wrapping; from outside the list, the first or the last. */
function next(list: HTMLElement[], from: Element | null, step: 1 | -1): HTMLElement | undefined {
  const at = list.findIndex((element) => element === from);
  if (at < 0) return step > 0 ? list[0] : list[list.length - 1];
  return list[(at + step + list.length) % list.length];
}

/** What a {@link Popup} needs. */
export interface PopupProps {
  /** The menu's accessible name. */
  label: string;
  /** Width in CSS pixels. */
  width: number;
  /** Whether the first item takes the focus when the menu appears; otherwise the menu does. */
  focusFirst: boolean;
  /** Closes the menu: Escape, or a press outside it and outside every menu button. */
  onClose: () => void;
  /** Moves to the menu before (`-1`) or after (`1`): ← and →. */
  onSwitch: (step: 1 | -1) => void;
  /** The menu's items. */
  children: ReactNode;
}

/** What every menu of the bar passes on to its {@link Popup}: focus and moves. */
export type MenuFrame = Omit<PopupProps, "label" | "width" | "children">;

/**
 * A menu of the bar in the panel window, `role="menu"`, its card at the window's
 * corner (panel.css): ↑ and ↓ move between its items (disabled
 * ones included, which do nothing when chosen), Home and End jump to the ends, Enter and
 * Space choose, Escape and Tab close, ← and → move to the neighbouring menu. The menu
 * holds the focus while it has no item yet; with `focusFirst`, the first item to appear
 * takes it. A press outside it closes it, except on a bar button with a popup (a menu
 * or the control center, `aria-haspopup`), whose own click switches or closes, and inside
 * an element marked `data-keeps-popup` (the pinned tray icons while the tray list is
 * open, as they may be dragged onto it). When the focused element leaves the page, the
 * menu takes the focus back. Remount it (new `key`) for each menu.
 * @param props - See {@link PopupProps}.
 * @returns The menu panel.
 */
export function Popup({ label, width, focusFirst, onClose, onSwitch, children }: PopupProps) {
  const menu = useRef<HTMLDivElement>(null);
  // Whether the first item has had the focus `focusFirst` promised; items may arrive late
  // (the window list), and once the user moved, the focus is theirs.
  const placed = useRef(false);

  useLayoutEffect(() => {
    const root = menu.current;
    if (!root) return;
    root.focus();
  }, []);

  // After every render: the items are children, so they may appear in any later one.
  useLayoutEffect(() => {
    const root = menu.current;
    if (!root || !focusFirst || placed.current) return;
    const first = stops(root)[0];
    if (!first) return;
    placed.current = true;
    if (document.activeElement === root) first.focus();
  });

  // A focused element that leaves the page (a pinned icon dragged into the list) drops the
  // focus to the body, out of reach of the menu's keys: the menu takes it back.
  useLayoutEffect(() => {
    const active = document.activeElement;
    if (active === null || active === document.body) menu.current?.focus();
  });

  useEffect(() => {
    const onPress = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Element)) return;
      if (menu.current?.contains(target) || target.closest("[aria-haspopup], [data-keeps-popup]")) return;
      onClose();
    };
    document.addEventListener("pointerdown", onPress, true);
    return () => document.removeEventListener("pointerdown", onPress, true);
  }, [onClose]);

  const onKeyDown = (event: KeyboardEvent) => {
    const root = menu.current;
    if (!root) return;
    const active = document.activeElement;
    switch (event.key) {
      case "ArrowDown":
      case "ArrowUp":
        next(stops(root), active, event.key === "ArrowDown" ? 1 : -1)?.focus();
        break;
      case "Home":
        stops(root)[0]?.focus();
        break;
      case "End":
        stops(root).at(-1)?.focus();
        break;
      case "ArrowLeft":
      case "ArrowRight":
        onSwitch(event.key === "ArrowRight" ? 1 : -1);
        break;
      case "Enter":
      case " ":
        // Handled here so that the native activation of a focused button does not fire twice.
        if (active instanceof HTMLElement && active !== root && root.contains(active)) active.click();
        break;
      case "Escape":
      case "Tab":
        onClose();
        break;
      default:
        return;
    }
    event.preventDefault();
  };

  return (
    <div ref={menu} className="berth-panel berth-popup" role="menu" aria-label={label} tabIndex={-1} style={{ width }} onKeyDown={onKeyDown}>
      {children}
    </div>
  );
}

/** What a {@link MenuItem} needs. */
export interface MenuItemProps {
  /** The visible text, also the accessible name. */
  label: string;
  /** The shortcut shown on the right in the second ink, such as « Win L ». */
  shortcut?: string;
  /** An icon shown on the right in the second ink, in place of a shortcut. */
  icon?: ReactNode;
  /** The same shortcut in `aria-keyshortcuts` syntax, such as `Meta+L`. */
  keys?: string;
  /** Greys the item out; it stays reachable but does nothing. */
  disabled?: boolean;
  /** Draws the item in the danger tone (`data-tone="danger"`, menu.css), for a destructive choice. */
  danger?: boolean;
  /** Called when the item is chosen. */
  onSelect: () => void;
}

/**
 * One 30 px row of a {@link Popup}.
 * @param props - See {@link MenuItemProps}.
 * @returns The menu item.
 */
export function MenuItem({ label, shortcut, icon, keys, disabled = false, danger = false, onSelect }: MenuItemProps) {
  return (
    <button
      type="button"
      className="berth-mi"
      role="menuitem"
      tabIndex={-1}
      aria-disabled={disabled}
      aria-keyshortcuts={keys}
      data-tone={danger ? "danger" : undefined}
      onClick={disabled ? undefined : onSelect}
    >
      <span className="berth-mi-label">{label}</span>
      {shortcut ? (
        <span className="berth-mi-key" aria-hidden="true">
          {shortcut}
        </span>
      ) : icon ? (
        <span className="berth-mi-key berth-mi-icon" aria-hidden="true">
          {icon}
        </span>
      ) : null}
    </button>
  );
}

/**
 * The hairline between two groups of a {@link Popup}.
 * @returns The separator.
 */
export function MenuRule() {
  return <div className="berth-rule" role="separator" />;
}
