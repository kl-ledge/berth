// Renders the top bar's right side (pinned tray icons and the status pictograms) at the
// screen scales of Windows (100, 125, 150 %) times bar scales (75 to 150 %), and the
// speaker, Wi-Fi and plugged-in battery at every level, then lays the captures out on one sheet, each one
// magnified 4 times pixel for pixel so that a blurred line shows.
// Usage: node tools/render/bar-icons.cjs <out.png> [theme=dark|light]
// Needs `pnpm --filter @berth/app build`. The tray icons stand in for what applications give:
// bitmaps drawn at the screen's small-icon size (16, 20, 24 px), with one-pixel lines.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [out, theme = "dark"] = process.argv.slice(2);
if (!out) throw new Error("usage: bar-icons.cjs <out.png> [theme]");

const MIME = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".woff": "font/woff" };
const dist = path.join(root, "apps/berth/dist");
const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  const file = path.join(dist, name === "/" ? "index.html" : name);
  if (!file.startsWith(dist) || !fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": MIME[path.extname(file)] || "application/octet-stream" }).end(fs.readFileSync(file));
});

const STATUS = {
  volume: { percent: 65, muted: false },
  network: { kind: "wired" },
  battery: { percent: 80, charging: false, filling: false, minutesLeft: null },
  outputs: [{ id: "out-1", name: "Haut-parleurs", current: true }],
  bluetooth: "on",
  darkMode: theme === "dark",
  dnd: false,
};
const TRAY = {
  pinned: [
    { key: "guid:{a}", tip: "Discord", name: "Discord", imageId: "img-#5865f2" },
    { key: "guid:{b}", tip: "Steam", name: "Steam", imageId: "img-#1b2838" },
  ],
  hidden: [],
};

const SCALES = [1, 1.25, 1.5];
const ROWS = [
  ...SCALES.map((dpr) => ({
    title: `Écran ${dpr * 100} % : barre à 75, 100, 110, 150 %`,
    cells: [75, 100, 110, 150].map((pct) => ({ dpr, pct, status: STATUS, tray: true })),
  })),
  ...SCALES.map((dpr) => ({
    title: `Écran ${dpr * 100} %, barre 100 % : muet, 0, 20, 50, 90 %`,
    cells: [
      { percent: 40, muted: true },
      { percent: 0, muted: false },
      { percent: 20, muted: false },
      { percent: 50, muted: false },
      { percent: 90, muted: false },
    ].map((volume) => ({ dpr, pct: 100, status: { ...STATUS, volume, battery: null } })),
  })),
  ...SCALES.map((dpr) => ({
    title: `Écran ${dpr * 100} %, barre 100 % : Wi-Fi 1 à 4 barres, hors ligne`,
    cells: [{ kind: "wifi", bars: 1 }, { kind: "wifi", bars: 2 }, { kind: "wifi", bars: 3 }, { kind: "wifi", bars: 4 }, { kind: "offline" }].map(
      (network) => ({ dpr, pct: 100, status: { ...STATUS, volume: null, battery: null, network } }),
    ),
  })),
  ...SCALES.map((dpr) => ({
    title: `Écran ${dpr * 100} %, barre 100 % : batterie à 80 %, puis branchée à 0, 10, 50, 80, 100 %`,
    cells: [
      { percent: 80, charging: false, filling: false, minutesLeft: null },
      ...[0, 10, 50, 80, 100].map((percent) => ({ percent, charging: true, filling: percent < 100, minutesLeft: null })),
    ].map((battery) => ({
      dpr,
      pct: 100,
      status: { ...STATUS, volume: null, battery },
    })),
  })),
];

/** One capture: the bar's right group (tray, rule, status) or the status button alone. */
async function capture(browser, base, cell) {
  const context = await browser.newContext({
    viewport: { width: 900, height: Math.ceil((32 * cell.pct) / 100) + 8 },
    deviceScaleFactor: cell.dpr,
    colorScheme: theme,
    locale: "fr-FR",
  });
  const snapshot = {
    ...fixture,
    bar: { app: null, tray: cell.tray ? TRAY : { pinned: [], hidden: [] }, status: cell.status, brightness: [], panel: null },
    settings: { ...fixture.settings, barPct: cell.pct, surface: "opaque" },
  };
  await context.addInitScript(
    ({ snap }) => {
      let callbacks = 0;
      // An application's tray bitmap at the screen's small-icon size: a filled square with a
      // one-pixel frame and a one-pixel cross, which blur at once if resampled.
      const trayImage = (color) => {
        const side = Math.round(16 * window.devicePixelRatio);
        const canvas = document.createElement("canvas");
        canvas.width = canvas.height = side;
        const g = canvas.getContext("2d");
        g.fillStyle = color;
        g.fillRect(0, 0, side, side);
        g.fillStyle = "#fff";
        g.fillRect(2, 2, side - 4, 1);
        g.fillRect(2, side - 3, side - 4, 1);
        g.fillRect(2, 2, 1, side - 4);
        g.fillRect(side - 3, 2, 1, side - 4);
        g.fillRect(Math.floor(side / 2), 4, 1, side - 8);
        g.fillRect(4, Math.floor(side / 2), side - 8, 1);
        return canvas.toDataURL("image/png");
      };
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "bar-1" }, currentWebview: { windowLabel: "bar-1", label: "bar-1" } },
        transformCallback: () => ++callbacks,
        invoke: async (cmd, args) => {
          if (cmd === "get_snapshot") return snap;
          if (cmd === "tray_image") return trayImage(args.id.slice(4));
          if (cmd === "recycle_bin_is_empty") return false;
          if (cmd === "bar_glass") return false;
          return null;
        },
      };
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
    },
    { snap: snapshot },
  );
  const page = await context.newPage();
  page.on("pageerror", (e) => console.log("pageerror:", e.message));
  await page.goto(`${base}/index.html?view=bar&monitor=primary`);
  await page.addStyleTag({ content: `html{background:${theme === "dark" ? "#191612" : "#e1dcd6"} !important}` });
  await page.waitForSelector(".berth-bar-state svg");
  if (cell.tray)
    await page.waitForFunction(() => [...document.querySelectorAll(".berth-tray-icon img")].every((img) => img.complete && img.naturalWidth > 0));
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(50);
  const target = cell.tray ? page.locator(".berth-bar-group").last() : page.locator(".berth-bar-state");
  const box = await target.boundingBox();
  // The clock is left out: the group stops at the status button.
  const state = await page.locator(".berth-bar-state").boundingBox();
  const clip = { x: box.x, y: box.y, width: state.x + state.width - box.x, height: box.height };
  const png = await page.screenshot({ clip });
  await context.close();
  return png.toString("base64");
}

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  const rows = [];
  for (const row of ROWS) {
    const shots = [];
    for (const cell of row.cells) shots.push(await capture(browser, base, cell));
    rows.push({ title: row.title, shots });
  }
  // The sheet, at scale 1: each capture's pixels drawn 4 × 4, nearest neighbour.
  const sheet = await browser.newPage({ viewport: { width: 2400, height: 400 }, deviceScaleFactor: 1 });
  const html = rows
    .map((row) => `<h2>${row.title}</h2><div class="row">${row.shots.map((png) => `<img src="data:image/png;base64,${png}">`).join("")}</div>`)
    .join("");
  await sheet.setContent(
    `<style>body{margin:16px;background:#2b2723;color:#e8e2da;font:13px sans-serif}h2{font-size:13px;font-weight:500;margin:14px 0 6px}` +
      `.row{display:flex;gap:16px;align-items:flex-start}img{flex:none;image-rendering:pixelated}</style>${html}`,
  );
  await sheet.evaluate(() =>
    Promise.all(
      [...document.images].map((img) =>
        img.decode().then(() => {
          img.style.width = `${img.naturalWidth * 4}px`;
        }),
      ),
    ),
  );
  await sheet.screenshot({ path: out, fullPage: true });
  console.log(out);
  await browser.close();
  server.close();
})();
