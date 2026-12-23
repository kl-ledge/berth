// The OpenRig missions widget's views for the render tools: the missions of
// docs/mockups/berth-missions-widget.dc.html. Times count back from the tools' fixed clock, 14:32 on
// 6 December 2026. Cards are in the source's order: mine, waiting, running, the oldest first in
// each (the mockup lists the newest first; the spec and the Rust source sort the oldest first).
// Fake data only.
const ago = (minutes) => new Date(2026, 11, 6, 14, 32 - minutes, 0).toISOString();

const card = (id, column, kind, title, seat, minutes, text = null, news = false) => ({
  id: `qitem-${id}`,
  column,
  kind,
  title,
  seat,
  since: ago(minutes),
  text,
  news,
});
/** The source's cut: 120 characters, `…` included. */
const cut = (text) => (text.length > 120 ? text.slice(0, 119) + "…" : text);

const bug = card("bug", "mine", "permission", "Bug de veille du panneau", "dev-rust", 6, "Bash");
const widget = card(
  "widget",
  "mine",
  "question",
  "Widget Missions OpenRig",
  "pilot-lead",
  14,
  "Tu valides la maquette du widget, ou tu veux revoir la grande taille ?",
  true,
);
const release = card(
  "release",
  "mine",
  "team_choice",
  "Release v0.23.0",
  "pilot-lead",
  60,
  "Publier maintenant ou attendre le correctif de veille ?",
);
const spec = card("spec", "waiting", "unclaimed", "Spec du widget Missions", "dev-rust", 22);
const dock = card("dock", "waiting", "stalled", "Rendus Windows du dock", "review-qa", 120);
const fix = card("fix", "running", "working", "Correctif de veille", "dev-rust", 3, "Test de reprise sur le banc", true);
const mock = card("mock", "running", "working", "Maquette Missions", "design-ux", 8, "Planche des états dessinée");
const archive = card("archive", "running", "working", "Archive du tableau", "dev-rust", 25, "Pagination des archives");
const icons = card("icons", "running", "working", "Icônes de barre", "design-ux", 40, "Contraste vérifié en clair");

const oldestFirst = (a, b) => (a.since < b.since ? -1 : a.since > b.since ? 1 : a.id < b.id ? -1 : 1);
const rank = { mine: 0, waiting: 1, running: 2 };
/** The published value: cards sorted and cut as the source does (8 mine, then 12 others). */
function ok(cards, extra = {}, partial = false) {
  const sorted = [...cards].sort((a, b) => rank[a.column] - rank[b.column] || oldestFirst(a, b));
  const count = (col) => cards.filter((c) => c.column === col).length;
  const counts = { mine: count("mine"), waiting: count("waiting"), running: count("running"), delivered: 0, ...extra };
  const mines = sorted.filter((c) => c.column === "mine").slice(0, 8);
  const others = sorted.filter((c) => c.column !== "mine").slice(0, 12);
  return { state: "ok", partial, counts, cards: [...mines, ...others] };
}
const only = (state) => ({ state, partial: false, counts: { mine: 0, waiting: 0, running: 0, delivered: 0 }, cards: [] });

// « Beaucoup de missions »: 7 mine, 3 waiting, 12 running, 14 delivered, a 300-character title.
const longTitle = cut("Refondre la synchronisation des réglages entre écrans pour que chaque écran garde sa disposition, ".repeat(3).slice(0, 300));
const many = [
  card(
    "sync",
    "mine",
    "question",
    longTitle,
    "pilot-lead",
    3 * 1440,
    "Garder une disposition par écran, ou une seule disposition qui se répète sur tous les écrans branchés, y compris ceux qu’on…",
  ),
  bug,
  card("widget", "mine", "question", "Widget Missions OpenRig", "pilot-lead", 2, "Tu valides la maquette ?"),
  ...["Thème clair du dock", "Raccourcis du lanceur", "Notes de version", "Cache des icônes"].map((t, i) =>
    card(`m${i}`, "mine", "question", t, "review-qa", 30 + i * 10, "Ça te va ?"),
  ),
  spec,
  dock,
  card("blocked", "waiting", "blocked", "Mise à jour de Tauri", "dev-rust", 300),
  ...Array.from({ length: 12 }, (_, i) => card(`r${i}`, "running", "working", `Tâche en cours ${i + 1}`, "dev-rust", 5 + i, "Au travail")),
];
// Two 120-character titles and texts (the source's cut).
const longText = (text) => cut(text.padEnd(130, " et la suite du texte"));
const long = [
  card(
    "l1",
    "mine",
    "question",
    longText("Refondre la synchronisation des réglages entre écrans pour que chaque écran garde sa disposition"),
    "ops-lead",
    40,
    longText("Garder une disposition par écran, ou une seule disposition qui se répète sur tous les écrans branchés ?"),
  ),
  card(
    "l2",
    "mine",
    "team_choice",
    longText("Choisir la forme de la grande tuile du widget Missions OpenRig après la relecture de la maquette"),
    "pilot-lead",
    12,
    longText("Cartes empilées ou une seule carte avec la liste dessous, et que faire des missions livrées dans le pied ?"),
  ),
  card(
    "l3",
    "waiting",
    "held",
    longText("Une mission en attente au titre beaucoup trop long pour tenir sur une seule ligne de la tuile"),
    "harry",
    90,
  ),
  card(
    "l4",
    "running",
    "working",
    longText("Une mission en cours au titre lui aussi beaucoup trop long pour tenir sur une seule ligne"),
    "dev-rust",
    5,
    longText("Un fait du moment très long qui ne tient pas non plus sur une seule ligne de la grande tuile"),
  ),
];

/** The `widgets["ledge-missions"]` entry per state name. */
const MISSIONS = {
  waiting: ok([bug, widget, release, spec, dock, fix, mock, archive, icons], { delivered: 5 }),
  calm: ok([spec, dock, fix, mock, archive, icons], { delivered: 5 }),
  crowd: ok(many, { delivered: 14 }),
  one: ok([release, spec, dock, fix, mock, archive, icons], { delivered: 5 }),
  // An authorisation asked by a seat: no tool is known, so « Autorisation de dev-rust » alone.
  permission: ok([{ ...bug, text: null }, card("q", "mine", "question", "Ordre des lots", "ops-lead", 20, "Lot 2 avant le lot 3 ?")], {
    delivered: 1,
  }),
  long: ok(long, { delivered: 2 }),
  waits: ok([spec, dock]),
  empty: ok([], { delivered: 2 }),
  none: ok([]),
  partial: ok([fix, mock], { delivered: 1 }, true),
  loading: null,
  offline: only("offline"),
  outdated: only("outdated"),
  stopped: only("stopped"),
  unreachable: only("unreachable"),
  absent: only("absent"),
};

module.exports = { MISSIONS };
