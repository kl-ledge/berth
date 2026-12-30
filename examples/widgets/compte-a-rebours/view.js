// Berth calls render() when the tile opens, at every minute, and when its size, a setting or the
// theme changes. Drawing the whole tile again each time is the simplest way.

const STYLE = `<style>
  .cd { height: 100%; display: flex; flex-direction: column; justify-content: space-between; }
  .title { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .days { font-size: 46px; font-weight: 600; line-height: 1; }
  .weeks { font-size: 18px; font-weight: 600; }
  .soft { color: var(--at-ink2); font-size: 12px; }
  .row { display: flex; justify-content: space-between; align-items: flex-end; }
  .row > :last-child { text-align: right; }
  .dots { display: grid; grid-template-columns: repeat(14, 1fr); gap: 7px; }
  .dots i { aspect-ratio: 1; border-radius: 50%; background: var(--at-coral); }
</style>`;

export function render(tile, { size, now, settings }) {
  const [year, month, day] = settings.date.split("-").map(Number);
  const target = new Date(year, month - 1, day);
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  // Rounded: a day of a clock change lasts 23 or 25 hours.
  const days = Math.max(0, Math.round((target - today) / 86_400_000));
  const date = target.toLocaleDateString("fr-FR", { weekday: "long", day: "numeric", month: "long" });

  const count = `<div><div class="days">${days}</div><div class="soft">${days > 1 ? "jours restants" : "jour restant"}</div></div>`;
  const detail = `<div><div class="weeks">${Math.floor(days / 7)} sem. ${days % 7} j</div><div class="soft">${date}</div></div>`;
  // One dot per day, up to seven rows.
  const dots = `<div class="dots">${"<i></i>".repeat(Math.min(days, 98))}</div>`;

  tile.innerHTML = `${STYLE}<div class="cd">
    <div class="title"></div>
    ${size === "large" ? dots : ""}
    ${size === "small" ? count : `<div class="row">${count}${detail}</div>`}
  </div>`;
  // What a person typed goes in as text, never as HTML.
  tile.querySelector(".title").textContent = settings.titre;
}
