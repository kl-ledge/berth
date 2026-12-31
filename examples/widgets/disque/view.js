// The program, disque.ps1, measures the disks; this only shows what it gave last.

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

// The disks to show; nothing until the program has spoken, as `data` is then an empty object.
const chosen = ({ data, settings }) => data.disks?.filter(({ name }) => settings.disque === null || name === settings.disque);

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
  const found = chosen({ data, settings });
  const lines = found?.map((disk) => line(disk, width > 200));
  if (lines?.length) disks.replaceChildren(...lines);
  else disks.replaceChildren(make("span", "dq-said", found ? "Ce disque est absent." : "Mesure en cours…"));
}

// The line of the top bar: three disks at most, and what the program can be asked for in its menu.
export function bar({ data, settings }) {
  const found = chosen({ data, settings });
  const shown = found?.slice(0, 3) ?? [];
  const texts = shown.map(({ name, free, total }) => ({ text: `${name} ${size(free)}`, tone: free < total / 10 ? "error" : "normal" }));
  const none = { text: found ? "Disque absent" : "Mesure en cours…", tone: "soft" };
  return {
    parts: [{ icon: "M4 6a8 3 0 1 0 16 0a8 3 0 1 0-16 0M4 6v12a8 3 0 0 0 16 0V6", tone: "soft" }, ...(texts.length ? texts : [none])],
    title: shown.length ? shown.map(({ name, total }) => `${name} ${size(total)} en tout`).join(", ") : null,
    menu: [{ label: "Mesurer maintenant", action: "measure", icon: "M20 11a8 8 0 1 0-2.3 5.7M20 5v6h-6" }],
  };
}
