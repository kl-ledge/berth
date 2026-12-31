// The program, disque.ps1, measures the disks; this only draws what it gave last.

const STYLE = `
  .dq { height: 100%; display: flex; flex-direction: column; gap: 10px; }
  .dq-disks { flex: 1; min-height: 0; overflow: hidden; display: flex; flex-direction: column; gap: 10px; }
  .dq-line { display: flex; justify-content: space-between; gap: 8px; white-space: nowrap; }
  .dq-line b { font-weight: 600; }
  .dq-line span, .dq-said { color: var(--at-ink2); font-size: 12px; }
  .dq-bar { height: 6px; margin-top: 5px; border-radius: 3px; background: color-mix(in srgb, currentColor 15%, transparent); }
  .dq-bar i { display: block; height: 100%; border-radius: 3px; background: var(--at-coral); }
  .dq-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .dq-said { overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-height: 15px; }
  /* One column: the message has its own lines, above the button and in place of the bars. */
  .dq-small .dq-foot { flex-direction: column-reverse; align-items: flex-start; gap: 5px; }
  .dq-small:has(.dq-foot .dq-said:not(:empty)) .dq-bar { display: none; }
  .dq-small:has(.dq-foot .dq-said:not(:empty)) .dq-disks { gap: 2px; }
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

// Says `text` for ten seconds; its tooltip has it whole.
let clearing;
function tell(text) {
  said.textContent = said.title = text;
  clearTimeout(clearing);
  if (text) clearing = setTimeout(() => tell(""), 10_000);
}

button.onclick = async () => {
  tell("");
  try {
    await send("measure");
    tell("À jour");
  } catch (error) {
    tell(error.message);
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

export function render(tile, { width, data, settings, ...berth }) {
  ({ send } = berth);
  if (!button.isConnected) {
    const foot = make("div", "dq-foot");
    foot.append(button, said);
    const all = make("div", "dq");
    all.append(disks, foot);
    tile.replaceChildren(make("style", "", STYLE), all);
  }
  tile.lastElementChild.classList.toggle("dq-small", width <= 200);
  // Until the program has spoken, `data` is an empty object.
  const found = data.disks?.filter(({ name }) => settings.disque === null || name === settings.disque);
  const lines = found?.map((disk) => line(disk, width > 200));
  if (lines?.length) disks.replaceChildren(...lines);
  else disks.replaceChildren(make("span", "dq-said", found ? "Ce disque est absent." : "Mesure en cours…"));
}
