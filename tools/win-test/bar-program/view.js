// The trial installs this widget under several names (bar-program.ps1): each must see its own program's
// data alone. `seen` keeps whose data came.
const seen = new Set();
globalThis.seen = seen;

const line = ({ who, n, asked, last }) => (who ? `${who} ${n} ${asked} ${last}` : "attend");

export function render(tile, { data }) {
  tile.textContent = line(data);
}

export function bar({ data }) {
  if (data.who) seen.add(data.who);
  return {
    parts: [{ text: line(data) }],
    menu: [
      { label: "Compter", action: "count", payload: { de: data.who ?? null } },
      { label: "Rater", action: "fail", payload: { de: "charge-cachee" } },
      { label: "Interdit", action: "blocked", disabled: true },
    ],
  };
}
