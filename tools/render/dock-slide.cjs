// Renders the dock's slide (ADR 0012) as a filmstrip: the built dock view at rest, then the
// frames of a hide at 100 %, each the bottom of a screen with the dock window lowered as
// `berth-core::dock::Slide` lowers it. Under glass a stand-in plate (a CSS blur of the
// wallpaper; the real one is Windows' acrylic) is drawn on the shell and lowered with it, as
// `Plate::move_with` moves both in one batch.
// Usage: node tools/render/dock-slide.cjs <outDir> [theme=dark|light] [opaque|translucent]
// Needs `pnpm --filter @berth/app build`.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark", surface = "opaque"] = process.argv.slice(2);
if (!outDir) throw new Error("usage: dock-slide.cjs <outDir> [theme] [opaque|translucent]");
const glass = surface !== "opaque";
fs.mkdirSync(outDir, { recursive: true });

const iconOf = (color, letter) =>
  "data:image/svg+xml;base64," +
  Buffer.from(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="14" fill="${color}"/>` +
      `<text x="32" y="43" font-family="sans-serif" font-size="30" font-weight="700" fill="#fff" text-anchor="middle">${letter}</text></svg>`,
  ).toString("base64");
const icons = { a: iconOf("#3d7bd6", "F"), b: iconOf("#d6543d", "L"), c: iconOf("#2a7ab8", "C"), d: iconOf("#2f9e5b", "G") };
const app = (key, name, iconId, running) => ({ kind: "app", key, name, iconId, pinned: true, running, active: false, separatorAfter: false });
const items = [
  app("exe:a", "Explorateur de fichiers", "a", true),
  app("exe:b", "Ledge", "b", false),
  app("exe:c", "Visual Studio Code", "c", true),
  app("exe:d", "Google Chrome", "d", true),
];

// The dock at 100 %: icon 32, strip 10 + 32 + 26 = 68 (`dock_reserve`), the window on its hover
// rectangle, round(0.62 × 32) + 44 taller, round(1.1 × 32) wider on each side.
const PCT = 100;
const ICON = 32;
const GAP = 12;
const STRIP = 10 + ICON + 26;
const WIDTH = 32 + items.length * ICON + GAP * (items.length - 1) + 2 * Math.round(1.1 * ICON);
const HEIGHT = STRIP + Math.round(0.62 * ICON) + 44;
const SLIDE_MS = 200;
const FRAMES = [0, 33, 67, 100, 133, 167, 200];
const WALLPAPER = "linear-gradient(120deg, #2b4c7e 0%, #c0392b 35%, #f4d03f 55%, #1e8449 75%, #f5f5f5 100%)";

/** `Slide::offset`: the cubic ease-in-out of the progress, times the strip's height, rounded. */
const ease = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
const offset = (ms) => Math.round(ease(Math.min(1, ms / SLIDE_MS)) * STRIP);

const MIME = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".woff": "font/woff" };
const dist = path.join(root, "apps/berth/dist");
const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  const file = path.join(dist, name === "/" ? "index.html" : name);
  if (!file.startsWith(dist) || !fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": MIME[path.extname(file)] || "application/octet-stream" }).end(fs.readFileSync(file));
});

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();

  // 1. The dock window alone, transparent around the shell, and where the shell stands in it.
  const context = await browser.newContext({ viewport: { width: WIDTH, height: HEIGHT }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
  const snapshot = {
    ...fixture,
    settings: { ...fixture.settings, surface, glassPct: glass ? 100 : 0 },
    dock: { items, screens: [], pct: PCT, gap: GAP, magnify: true },
  };
  await context.addInitScript(
    ({ snap, icons, glassOn }) => {
      let callbacks = 0;
      window.__TAURI_INTERNALS__ = {
        transformCallback: () => ++callbacks,
        metadata: { currentWindow: { label: "dock" }, currentWebview: { windowLabel: "dock", label: "dock" } },
        invoke: async (cmd, args) => {
          if (cmd === "get_snapshot") return snap;
          if (cmd === "dock_icon") return icons[args.id] ?? null;
          if (cmd === "dock_glass") return glassOn;
          return null;
        },
      };
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
    },
    { snap: snapshot, icons, glassOn: glass },
  );
  const page = await context.newPage();
  page.on("pageerror", (e) => console.log("pageerror:", e.message));
  await page.goto(`${base}/index.html?view=dock`);
  await page.addStyleTag({ content: "html,body{background:transparent !important}" });
  await page.waitForSelector(".berth-dock-shell .dk img");
  await page.evaluate(() => document.fonts.ready);
  const shell = await page.locator(".berth-dock-shell").boundingBox();
  const dock = (await page.screenshot({ omitBackground: true })).toString("base64");
  await context.close();

  // 2. The filmstrip: per frame, the screen's bottom with the window lowered by the slide.
  const cell = (ms) => {
    const y = offset(ms);
    const plate = glass
      ? `<div class="plate" style="left:${shell.x}px;top:${shell.y + y}px;width:${shell.width}px;height:${shell.height}px"></div>`
      : "";
    return (
      `<figure><div class="screen">${plate}<img src="data:image/png;base64,${dock}" style="top:${y}px"></div>` +
      `<figcaption>${ms} ms · ${y} px</figcaption></figure>`
    );
  };
  const html = `<!doctype html><html lang="fr"><style>
    body{margin:0;padding:12px;background:${theme === "dark" ? "#0f0d0b" : "#f3f0ec"};font:12px system-ui;color:${theme === "dark" ? "#d8d2ca" : "#3b3631"};display:flex;gap:10px}
    figure{margin:0}
    .screen{position:relative;width:${WIDTH}px;height:${HEIGHT}px;overflow:hidden;background:${WALLPAPER};border-bottom:3px solid #000}
    .screen img{position:absolute;left:0;width:${WIDTH}px;height:${HEIGHT}px}
    .plate{position:absolute;border-radius:8px;backdrop-filter:blur(30px) saturate(1.25);background:rgba(${theme === "dark" ? "32,32,32,.55" : "243,243,243,.55"});box-shadow:0 8px 24px rgba(0,0,0,.35)}
    figcaption{text-align:center;margin-top:6px}
  </style><body>${FRAMES.map(cell).join("")}</body></html>`;
  const strip = await browser.newPage({ viewport: { width: 24 + FRAMES.length * (WIDTH + 10), height: HEIGHT + 50 }, deviceScaleFactor: 2 });
  await strip.setContent(html);
  const file = path.join(outDir, `dock-slide-${surface}-${theme}.png`);
  await strip.screenshot({ path: file, fullPage: true });
  console.log(file);
  await browser.close();
  server.close();
})();
