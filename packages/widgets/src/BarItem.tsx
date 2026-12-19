import type { CSSProperties, ReactNode } from "react";

const item: CSSProperties = {
  display: "flex",
  alignItems: "center",
  gap: 6,
  // Short of room, the BarText gives way first (ellipsis); past that the item clips its
  // own content, so that two items never overlap.
  flex: "0 1 auto",
  minWidth: 0,
  overflow: "hidden",
  height: 24,
  whiteSpace: "nowrap",
  color: "var(--at-ink)",
};

/** Secondary text in a bar item: the bar's second ink. */
export const barCaption: CSSProperties = { color: "var(--at-ink2)" };

/**
 * The frame of one widget's view in the top bar: a single 24 px line that never wraps,
 * named for assistive technology by `label`.
 * @param props - `label`, the widget's name; `title`, the tooltip; `className` and `style`, extras for the frame; `children`, the line.
 * @returns The line.
 */
export function BarItem(props: {
  label: string;
  title?: string | undefined;
  children: ReactNode;
  className?: string | undefined;
  style?: CSSProperties | undefined;
}) {
  return (
    <div role="group" aria-label={props.label} title={props.title} className={props.className} style={{ ...item, ...props.style }}>
      {props.children}
    </div>
  );
}

/**
 * Text cut with an ellipsis past `maxWidth`, so that a long title cannot push the other
 * bar widgets away.
 * @param props - `text`, and `maxWidth` in pixels.
 * @returns The text.
 */
export function BarText(props: { text: string; maxWidth: number; style?: CSSProperties }) {
  return <span style={{ overflow: "hidden", textOverflow: "ellipsis", minWidth: 0, maxWidth: props.maxWidth, ...props.style }}>{props.text}</span>;
}
