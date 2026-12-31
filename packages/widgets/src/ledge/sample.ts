import { minutesBefore } from "../sampleTime";
import type { LedgeData, LedgeSession, LedgeStatus } from "./parse";

/**
 * Five made-up sessions, two of them waiting, for the gallery's preview.
 * @param now - The current time: the sessions' ages count back from it.
 * @returns The data, the oldest wait first.
 */
export function ledgeSample(now: Date): LedgeData {
  const session = (name: string, project: string, status: LedgeStatus, minutes: number, question: string | null = null): LedgeSession => ({
    id: `sample:${name.toLowerCase()}`,
    name,
    tool: "claude",
    project,
    status,
    question,
    since: minutesBefore(now, minutes).toISOString(),
  });
  return {
    state: "ok",
    sessions: [
      session("Iris", "Site web", "waiting", 12, "Option A ou B ?"),
      session("Nova", "Atelier", "waiting", 4, "Fusionner la branche ?"),
      session("Otto", "Atelier", "working", 7),
      session("Max", "Site web", "working", 2),
      session("Lu", "Carnet", "idle", 25),
    ],
  };
}
