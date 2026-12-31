// The program, disque.ps1, measures the disks; this only draws what it gave last.

const STYLE = `
  .dq { height: 100%; display: flex; flex-direction: column; gap: 10px; }
  .dq-disks { flex: 1; min-height: 0; overflow: hidden; display: flex; flex-direction: column; gap: 10px; }
  .dq-line { display: flex; justify-content: space-between; gap: 8px; white-space: nowrap; }
  .dq-line b { font-weight: 600; }
  .dq-line span, .dq-said { color: var(--at-ink2); font-size: 12px; }
  .dq-bar { height: 6px; margin-top: 5px; border-radius: 3px; background: color-mix(in srgb, currentColor 15%, transparent); }
  .dq-bar i { display: block; height: 100%; border-radius: 3px; background: var(--at-coral); }
  .dq-foot { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 2px 8px; }
  .dq-said { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .dq button { font: inherit; font-size: 12px; color: inherit; padding: 3px 9px; border: 0; border-radius: 7px; background: color-mix(in srgb, currentColor 12%, transparent); }`;

const make = (tag, className, text = "") => {
  const element = document.createElement(tag);
  element.className = className;
  // What comes from the program goes in as text, never as HTML.
  element.textContent = text;
  return element;
};

const size = (bytes) => `${Math.round(bytes / 1024 ** 3).toLocaleString("fr-FR")} Go`;

const disks = make("div", "dq-disks");
const said = make("span", "dq-said");
const button = make("button", "", "Actualiser");
let send;

button.onclick = async () => {
  said.textContent = said.title = "";
  try {
    await send("measure");
    said.textContent = "À jour";
  } catch (error) {
    // Short enough for the smallest tile; the reason is in the tooltip.
    said.textContent = "Échec";
    said.title = error.message;
  }
};

function line({ name, free, total }, wide) {
  const top = make("div", "dq-line");
  top.append(make("b", "", name), make("span", "", wide ? `${size(free)} libres sur ${size(total)}` : size(free)));
  const bar = make("div", "dq-bar");
  const used = make("i", "");
  used.style.width = `${Math.round(100 * (1 - free / total))}%`;
  bar.append(used);
  const disk = make("div", "");
  disk.append(top, bar);
  return disk;
}

export function render(tile, { width, data, ...berth }) {
  ({ send } = berth);
  if (!button.isConnected) {
    const foot = make("div", "dq-foot");
    foot.append(button, said);
    const all = make("div", "dq");
    all.append(disks, foot);
    tile.replaceChildren(make("style", "", STYLE), all);
  }
  // Until the program has spoken, `data` is an empty object.
  const found = data.disks?.map((disk) => line(disk, width > 200));
  disks.replaceChildren(...(found ?? [make("span", "dq-said", "Mesure en cours…")]));
}
