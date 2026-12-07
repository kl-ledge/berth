/**
 * A decorative line curve of recent values, drawn left to right.
 * @param props - The values (oldest first), the value at the top (default: the largest, at least 1), the stroke colour and the size in pixels.
 */
export function Sparkline(props: { values: readonly number[]; max?: number; color: string; width: number; height: number }) {
  const { values, color, width, height } = props;
  const top = props.max ?? Math.max(1, ...values);
  const pad = 1.5;
  const step = values.length > 1 ? width / (values.length - 1) : 0;
  const points = values
    .map((v, i) => {
      const y = height - pad - (Math.min(Math.max(v, 0), top) / top) * (height - 2 * pad);
      return `${(i * step).toFixed(1)},${y.toFixed(1)}`;
    })
    .join(" ");
  return (
    <svg aria-hidden="true" width={width} height={height} viewBox={`0 0 ${width} ${height}`} style={{ display: "block" }}>
      {values.length > 1 && (
        <polyline points={points} fill="none" stroke={color} strokeWidth={1.5} strokeLinejoin="round" strokeLinecap="round" />
      )}
    </svg>
  );
}
