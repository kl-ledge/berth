// Berth calls render() when the tile opens, at every minute, and when its size, a setting or the
// theme changes. Drawing the whole tile again each time is the simplest way.

const STYLE = `<style>
  .cd { height: 100%; display: flex; flex-direction: column; justify-content: space-between; gap: 8px; }
  .title { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .days { font-size: 46px; font-weight: 600; line-height: 1; }
  .weeks { font-size: 18px; font-weight: 600; }
  .soft { color: var(--at-ink2); font-size: 12px; }
  .row { display: flex; justify-content: space-between; align-items: flex-end; }
  .row > :last-child { text-align: right; }
  .dots { display: grid; gap: 7px; }
  .dots i { aspect-ratio: 1; border-radius: 50%; background: var(--at-coral); }
</style>`;

/** The day counted to, and the days until it: negative once it is past. */
function until({ now, settings }) {
  const [year, month, day] = settings.date.split("-").map(Number);
  const target = new Date(year, month - 1, day);
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  // Rounded: a day of a clock change lasts 23 or 25 hours.
  const days = Math.round((target - today) / 86_400_000);
  return { days, date: target.toLocaleDateString("fr-FR", { weekday: "long", day: "numeric", month: "long" }) };
}

export function render(tile, { width, height, now, settings }) {
  const { days: left, date } = until({ now, settings });
  const days = Math.max(0, left);

  const count = `<div><div class="days">${days}</div><div class="soft">${days > 1 ? "jours restants" : "jour restant"}</div></div>`;
  const detail = `<div><div class="weeks">${Math.floor(days / 7)} sem. ${days % 7} j</div><div class="soft">${date}</div></div>`;

  // One dot per day, in whole weeks across, and as many rows as the title and the count leave.
  const across = 7 * Math.max(1, Math.round(width / 134));
  const pitch = (width + 7) / across;
  const down = Math.floor((height - 102 + 7) / pitch);
  const dots = `<div class="dots" style="grid-template-columns: repeat(${across}, 1fr)">${"<i></i>".repeat(Math.min(days, across * down))}</div>`;

  tile.innerHTML = `${STYLE}<div class="cd">
    <div class="title"></div>
    ${height > 200 ? dots : ""}
    ${width > 200 ? `<div class="row">${count}${detail}</div>` : count}
  </div>`;
  // What a person typed goes in as text, never as HTML.
  tile.querySelector(".title").textContent = settings.titre;
}

/** What has no shape or turns the writing: Berth refuses a line that holds some, and a pasted title may. */
const UNSEEN = /(?!\u200D|\uFE0F)[\p{C}\p{Default_Ignorable_Code_Point}\u2800]/gu;

// For the top bar, not active yet: Berth will call bar() at the start, at every minute and when a
// setting changes.
export function bar({ now, settings }) {
  const { days, date } = until({ now, settings });
  if (days < 0) return null;
  // A text of the line has 200 characters at most, and so may the title that a person typed.
  const title = [...settings.titre.replace(UNSEEN, "")].slice(0, 150).join("").trim();
  return {
    parts: [{ icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2" }, { text: `${days} j`, strong: true }],
    title: `${title} : ${date}`,
  };
}
