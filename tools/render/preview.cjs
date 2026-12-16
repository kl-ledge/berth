// Renders the built preview view with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/preview.cjs <outDir> [theme=dark|light]
// The dock's window previews: 2, 3, 5 and 8 windows, as Rust sends them on a screen 860 logical
// px wide, the mockup's (cards 220 px wide for 2 and 3, 164 for 5, a list for 8), with a window
// in front, sources of different ratios, one without a picture, one with a title too long for its
// card, and one card hovered. Windows paints each live picture over the rectangle the view reports
// in `preview_ready`; a coloured stand-in is drawn there, above the page, so that a wrong rectangle
// shows. Each image is the preview window as Rust fits it: the card plus 8 px on each side and
// 12 px below for the shadow.
// Exits with 1 when the view does not report one picture, with an area, for each window that has
// a source, and none for the list.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark"] = process.argv.slice(2);
if (!outDir) throw new Error("usage: preview.cjs <outDir> [theme]");
fs.mkdirSync(outDir, { recursive: true });

const LONG = "Une fenêtre au titre beaucoup trop long pour tenir dans une carte du dock";
const wide = { width: 1600, height: 1000 };
const video = { width: 1920, height: 1080 };
const tall = { width: 600, height: 1000 };
const win = (id, title, current, source) => ({ id, title, current, source });
const content = (opening, layout, windows) => ({ opening, name: "Navigateur", iconId: "browser", maxHeight: 600, layout, windows });
const CASES = [
  {
    name: "2-windows",
    hover: 1,
    content: content(1, { kind: "cards", width: 220 }, [
      win(1, "Boîte de réception", true, wide),
      win(2, "kruril/berth : Pull requests", false, video),
    ]),
  },
  {
    name: "3-windows",
    hover: 2,
    content: content(2, { kind: "cards", width: 220 }, [
      win(1, "Météo", false, tall),
      win(2, "Vidéo en cours de lecture", true, video),
      win(3, "Documentation", false, null),
    ]),
  },
  {
    name: "5-windows",
    hover: 4,
    content: content(3, { kind: "cards", width: 164 }, [
      win(1, "Boîte de réception", true, wide),
      win(2, "Agenda", false, video),
      win(3, "Météo", false, tall),
      win(4, LONG, false, wide),
      win(5, "Sans image", false, null),
    ]),
  },
  {
    name: "8-windows-list",
    hover: 3,
    content: content(4, { kind: "list" }, [
      win(1, "Boîte de réception", true, wide),
      win(2, "Agenda", false, video),
      win(3, LONG, false, wide),
      win(4, "Météo", false, tall),
      win(5, "Documentation", false, wide),
      win(6, "Recherche", false, null),
      win(7, "Notes de version", false, video),
      win(8, "Vidéo en cours de lecture", false, video),
    ]),
  },
];
const STAND_IN = ["#3f7fd6", "#d99a2b", "#4aa56b", "#9b5fc0", "#d6543d"];

/** Throws when `shots`, as the view reported them, are not the pictures `content` calls for. */
function checkShots(name, content, shots) {
  const pictured = content.layout.kind === "list" ? [] : content.windows.filter((w) => w.source !== null);
  const sorted = (items) => items.map((item) => item.id).sort((a, b) => a - b);
  const [expected, got] = [sorted(pictured), sorted(shots)].map((ids) => JSON.stringify(ids));
  if (expected !== got) throw new Error(`${name}: pictures reported for windows ${got}, expected ${expected}`);
  const flat = shots.find((s) => !(s.width > 0 && s.height > 0));
  if (flat) throw new Error(`${name}: the picture of window ${flat.id} has no area (${flat.width}x${flat.height})`);
}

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
  try {
    for (const shot of CASES) {
      const context = await browser.newContext({ viewport: { width: 400, height: 300 }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
      await context.addInitScript(
        ({ snap, content }) => {
          const icon =
            "data:image/svg+xml," +
            encodeURIComponent(
              '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="8" fill="#3f7fd6"/></svg>',
            );
          let callbacks = 0;
          window.__ready = null;
          window.__TAURI_INTERNALS__ = {
            transformCallback: () => ++callbacks,
            invoke: async (cmd, args) => {
              if (cmd === "get_snapshot") return snap;
              if (cmd === "preview_content") return content;
              if (cmd === "dock_icon") return icon;
              if (cmd === "plugin:event|listen") return args.handler;
              if (cmd === "preview_ready") window.__ready = args;
              return null;
            },
          };
          window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
        },
        { snap: fixture, content: shot.content },
      );
      const page = await context.newPage();
      page.on("pageerror", (e) => console.log("pageerror:", e.message));
      await page.goto(`${base}/index.html?view=preview`);
      await page.evaluate(() => document.fonts.ready);
      await page.waitForFunction(() => window.__ready !== null);
      const ready = await page.evaluate(() => window.__ready);
      checkShots(shot.name, shot.content, ready.shots);
      await page.setViewportSize({ width: ready.card.width + 16, height: ready.card.height + 12 });
      // The window is transparent over the desktop; a wallpaper-like ground stands in for it.
      await page.addStyleTag({ content: `html{background:${theme === "dark" ? "#191612" : "#e1dcd6"} !important}` });
      await page.hover(`.berth-preview-card:nth-child(${shot.hover})`);
      await page.evaluate(
        ({ shots, colours }) => {
          const layer = document.createElement("div");
          layer.style.cssText = "position:fixed;inset:0;pointer-events:none";
          shots.forEach((s, i) => {
            const d = document.createElement("div");
            d.style.cssText = `position:absolute;left:${s.x}px;top:${s.y}px;width:${s.width}px;height:${s.height}px;background:${colours[i % colours.length]}`;
            layer.append(d);
          });
          document.body.append(layer);
        },
        { shots: ready.shots, colours: STAND_IN },
      );
      await page.waitForTimeout(100);
      const file = path.join(outDir, `preview-${shot.name}-${theme}.png`);
      await page.screenshot({ path: file });
      console.log(file, `${ready.card.width}x${ready.card.height}`, `${ready.shots.length} pictures`);
      await context.close();
    }
  } finally {
    await browser.close();
    server.close();
  }
})().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
