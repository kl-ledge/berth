/**
 * The switch drawn at the end of a menu checkbox row; the row carries the state for assistive
 * technologies, the switch is only seen.
 * @param props - `on`, whether the switch is on.
 * @returns The switch.
 */
export function MenuSwitch({ on }: { on: boolean }) {
  return (
    <span className="berth-menu-switch" data-on={on} aria-hidden="true">
      <span />
    </span>
  );
}
