import type { BarWidgetProps } from "@berth/widgets";
import type { ExternalBar, ExternalBarPart, Tone } from "../../lib/snapshot";
import "./externalLine.css";

/** What an {@link ExternalLine} draws: the widget, and what Rust read of its line. */
export interface ExternalLineData {
  /** The widget's name. */
  name: string;
  /** Its icon, an SVG path on a 24 × 24 box. */
  glyph: string;
  /** Its line; `null` for a widget that declares none. */
  bar: ExternalBar | null;
}

/** An icon of the line. Its path was checked by Rust, and can only be a path here. */
function Icon({ d, tone }: { d: string; tone: Tone }) {
  return (
    <span className="berth-line-icon" data-part="icon" data-tone={tone}>
      <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true">
        <path d={d} />
      </svg>
    </span>
  );
}

function Part({ part }: { part: ExternalBarPart }) {
  if ("icon" in part) return <Icon d={part.icon} tone={part.tone} />;
  if ("badge" in part) {
    // Only a badge filled with the accent has an ink of its own over a see-through bar.
    const filled = part.tone === "accent" ? "berth-line-badge berth-filled" : "berth-line-badge";
    return (
      <span className={filled} data-part="badge" data-tone={part.tone}>
        {part.badge}
      </span>
    );
  }
  return (
    <span
      className="berth-line-text"
      data-part="text"
      data-tone={part.tone}
      data-strong={part.strong ? "" : undefined}
      data-shrink={part.shrink ? "" : undefined}
    >
      <span>{part.text}</span>
    </span>
  );
}

/**
 * What a line says in words, for assistive technology and for the tooltip: a text without room is hidden.
 * @param bar - A widget's line, if it declares one.
 * @returns The texts and badges, then the tooltip, or `undefined` when no line is shown.
 */
export function lineWords(bar: ExternalBar | null | undefined): string | undefined {
  if (bar?.state.kind !== "shown") return undefined;
  const { parts, title } = bar.state.line;
  const words = parts.flatMap((part) => ("text" in part ? [part.text] : "badge" in part ? [part.badge] : [])).join(" ");
  // The tooltip comes to the pointer alone.
  return [words, title].filter(Boolean).join(", ") || undefined;
}

/**
 * The line of an installed widget in the top bar, drawn from what Rust read of what its view
 * returned: no code nor HTML of the widget runs here. Without a line, its icon and its name.
 * @param props - `data`, see {@link ExternalLineData}.
 * @returns The line.
 */
export function ExternalLine({ data }: BarWidgetProps<ExternalLineData>) {
  const { name, glyph, bar } = data;
  if (bar?.state.kind === "shown") {
    return (
      <span className="berth-line" title={lineWords(bar)}>
        {bar.state.line.parts.map((part, index) => (
          <Part key={index} part={part} />
        ))}
      </span>
    );
  }
  return (
    <span className="berth-line" title={name}>
      <Icon d={glyph} tone="soft" />
      <Part part={{ text: name, tone: "soft", strong: false, shrink: false }} />
    </span>
  );
}
