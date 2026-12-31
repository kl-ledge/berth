import { minutesBefore } from "../sampleTime";
import type { MissionCard, MissionsData } from "./parse";

/**
 * Three made-up missions, one waiting for the user, for the gallery's preview.
 * @param now - The current time: the missions' ages count back from it.
 * @returns The data, in the source's order.
 */
export function missionsSample(now: Date): MissionsData {
  const card = (id: string, minutes: number, rest: Omit<MissionCard, "id" | "since" | "news">): MissionCard => ({
    id: `sample-${id}`,
    since: minutesBefore(now, minutes).toISOString(),
    news: false,
    ...rest,
  });
  return {
    state: "ok",
    partial: false,
    counts: { mine: 1, waiting: 0, running: 2, delivered: 5 },
    cards: [
      card("notes", 14, {
        column: "mine",
        kind: "question",
        title: "Notes de version",
        seat: "redaction",
        text: "Tu valides le texte, ou tu veux revoir l’introduction ?",
      }),
      card("gallery", 25, { column: "running", kind: "working", title: "Galerie de widgets", seat: "dev-vues", text: "Aperçu en grande taille" }),
      card("sizes", 8, { column: "running", kind: "working", title: "Tailles de tuiles", seat: "dev-rust", text: "Tests de la grille" }),
    ],
  };
}
