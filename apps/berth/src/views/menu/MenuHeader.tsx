import "./menu.css";

/**
 * A widget menu's header: the widget's icon in a chip, its name over the line that says where
 * its data comes from. Not a menu item (`role="none"`). Styled by its own classes, so the bar's
 * widget menu draws it the same in its panel.
 * @param props - `glyph`, the SVG path of the 24 × 24 icon (no chip without one); `name`; `line`.
 * @returns The header.
 */
export function MenuHeader({ glyph, name, line }: { glyph?: string | undefined; name: string; line: string }) {
  return (
    <div className="berth-menu-head" role="none">
      {glyph !== undefined && (
        <span className="berth-menu-head-chip">
          <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.8"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d={glyph} />
          </svg>
        </span>
      )}
      <span className="berth-menu-head-text">
        <span className="berth-menu-head-name">{name}</span>
        <span className="berth-menu-head-line">{line}</span>
      </span>
    </div>
  );
}
