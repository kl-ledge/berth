/**
 * Where the frame sits in the 92 px drawing for a window margin of `gap` px.
 * @param gap - The window margin in px.
 * @returns `inset` from the left, top and bottom, `middle` short of the centre.
 */
export function snapInset(gap: number): { inset: number; middle: number } {
  return { inset: 6 + gap / 2, middle: gap / 2 };
}

/**
 * « Aperçu d'aimantation »: the left half as the placement preview draws it (accent frame,
 * translucent accent fill), following the margin.
 * @param props - `gap`, the committed window margin in px.
 * @returns The row.
 */
export function SnapPreview({ gap }: { gap: number }) {
  const { inset, middle } = snapInset(gap);
  return (
    <div className="berth-row">
      <span className="berth-row-label">Aperçu d'aimantation</span>
      <div className="berth-snap" aria-hidden="true">
        <span
          className="berth-snap-frame"
          style={{ left: `${inset}px`, top: `${inset}px`, bottom: `${inset}px`, right: `calc(50% + ${middle}px)` }}
        />
        <span className="berth-snap-win" />
      </div>
      <span className="berth-row-desc">Cadre et fond transparent dans la couleur principale.</span>
    </div>
  );
}
