import { useEffect, useState } from "react";
import type { MediaState } from "../snapshot";

/** How often the bar moves between two snapshots while playing. */
const TICK_MS = 1_000;

function Bar(props: { positionMs: number; durationMs: number; playing: boolean }) {
  const { positionMs, durationMs, playing } = props;
  const [elapsed, setElapsed] = useState(0);
  useEffect(() => {
    if (!playing || durationMs <= 0) return;
    const start = Date.now();
    const timer = setInterval(() => setElapsed(Date.now() - start), TICK_MS);
    return () => clearInterval(timer);
  }, [playing, durationMs]);
  const ratio = durationMs > 0 ? Math.min(1, Math.max(0, (positionMs + elapsed) / durationMs)) : 0;
  const percent = Math.round(ratio * 1000) / 10;
  return (
    <div
      role="progressbar"
      aria-label="Progression"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(percent)}
      style={{ flex: "none", height: 3, borderRadius: 2, background: "var(--at-raise)" }}
    >
      <div style={{ width: `${percent}%`, height: 3, borderRadius: 2, background: "var(--at-coral)" }} />
    </div>
  );
}

/**
 * The track's progress: a relief track with its played part in coral. While
 * playing it moves on locally from the snapshot's position, which the app
 * only republishes on a seek or a change of track or state.
 * @param props - The media state, or `null` for an empty bar.
 */
export function Progress({ media }: { media: MediaState | null }) {
  // A new position, track or state starts the local clock again from the snapshot.
  const key = media ? `${media.title}|${media.positionMs}|${media.durationMs}|${media.playing}` : "none";
  return (
    <Bar
      key={key}
      positionMs={media?.positionMs ?? 0}
      durationMs={media?.durationMs ?? 0}
      playing={media?.playing ?? false}
    />
  );
}
