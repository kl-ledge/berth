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

/** The `widgets.ledge` entry per state name. */
const LEDGE = {
  waiting: { state: "ok", sessions: [nova, iris, otto, max, lu] },
  calm: { state: "ok", sessions: [otto, max, lu] },
  offline: { state: "offline", sessions: [] },
  absent: { state: "absent", sessions: [] },
};

module.exports = { LEDGE };
