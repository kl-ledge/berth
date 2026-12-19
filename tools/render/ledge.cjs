// The Ledge widget's views for the render tools: the sessions of packages/widgets/src/ledge tests.
// Times count back from the tools' fixed clock, 14:32 on 6 December 2026. Fake data only.
const ago = (minutes) => new Date(2026, 11, 6, 14, 32 - minutes, 0).toISOString();

const session = (name, status, minutes, question = null) => ({
  id: `local:${name.toLowerCase()}`,
  name,
  tool: "claude",
  project: "Berth",
  status,
  question,
  since: ago(minutes),
});
const nova = session("Nova", "waiting", 4, "Fusionner feat/lot-4 ?");
const iris = session("Iris", "waiting", 12, "Option A ou B ?");
const otto = session("Otto", "working", 4);
const max = session("Max", "working", 4);
const lu = session("Lu", "idle", 4);
// Two 120-character questions (the source's cut) and more sessions than the large tile shows.
const longQ = (text) => text.padEnd(119, " suite de la question").slice(0, 119) + "…";
const novaLong = session(
  "Nova",
  "waiting",
  4,
  longQ("Fusionner feat/lot-4 dans main après la revue de Lyssaen, puis relancer la suite e2e et publier la version"),
);
const irisLong = session(
  "Iris",
  "waiting",
  12,
  longQ("Option A ou B pour la mise en page de la grande tuile : cartes empilées ou une seule carte avec la liste dessous"),
);
const crowd = ["Bix", "Lu", "Ana", "Sol", "Kai", "Mia", "Rex", "Zoé", "Tom", "Eli", "Noa", "Ivy", "Ray"].map((name, i) =>
  session(name, i % 3 ? "working" : "idle", 4 + i),
);

/** The `widgets.ledge` entry per state name. */
const LEDGE = {
  waiting: { state: "ok", sessions: [nova, iris, otto, max, lu] },
  calm: { state: "ok", sessions: [otto, max, lu] },
  long: { state: "ok", sessions: [novaLong, irisLong, otto, max, lu] },
  one: { state: "ok", sessions: [novaLong, otto, ...crowd] },
  crowd: { state: "ok", sessions: [otto, max, ...crowd] },
  resting: { state: "ok", sessions: [lu] },
  empty: { state: "ok", sessions: [] },
  offline: { state: "offline", sessions: [] },
  absent: { state: "absent", sessions: [] },
};

module.exports = { LEDGE };
