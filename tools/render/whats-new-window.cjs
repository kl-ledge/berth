// Renders the built « Quoi de neuf » window with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/whats-new-window.cjs <outDir> [theme=dark|light]
// Shots, in a 640 × 700 window as Rust opens it (docs/mockups/whats-new-window/README.md):
//   - full:    0.17.3 installed, the 0.17.0 notes and video, full motion; the video is paused at 0:07 for a steady frame;
//   - reduced: the same under « Réduit »: the poster frame with « Lire » in the middle;
//   - several: 0.18.1 installed, versions 0.18.0 and 0.17.0, video of 0.17.0; 0.18.0's notes are a stub served by this script.
// Build the app first: pnpm --filter @berth/app build.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark"] = process.argv.slice(2);
if (!outDir) throw new Error("usage: whats-new-window.cjs <outDir> [theme]");
fs.mkdirSync(outDir, { recursive: true });
const dist = path.join(root, "apps/berth/dist");
if (!fs.existsSync(path.join(dist, "index.html"))) throw new Error("build the app first: pnpm --filter @berth/app build");

// A second release, so that the list shows one heading per version.
const STUB = {
  "/whats-new/0.18.0.json": {
    version: "0.18.0",
    features: [
      {
        title: "Les dossiers du dock",
        text: "Glisse une application sur une autre dans le dock : elles partagent un dossier, qui s'ouvre en éventail au clic.",
      },
      { title: "La météo heure par heure", text: "La tuile Météo en grand montre les douze prochaines heures, pluie comprise." },
    ],
  },
};

const MIME = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".css": "text/css",
  ".woff2": "font/woff2",
  ".woff": "font/woff",
  ".json": "application/json",
  ".webm": "video/webm",
};
const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  if (STUB[name]) return res.writeHead(200, { "content-type": MIME[".json"] }).end(JSON.stringify(STUB[name]));
  const file = path.join(dist, name === "/" ? "index.html" : name);
  if (!file.startsWith(dist) || !fs.existsSync(file)) return res.writeHead(404).end();
  const body = fs.readFileSync(file);
  // Chromium seeks a video only when the server answers byte ranges.
  const range = /bytes=(\d+)-(\d*)/.exec(req.headers.range || "");
  if (range) {
    const start = Number(range[1]);
    const end = range[2] ? Number(range[2]) : body.length - 1;
    return res
      .writeHead(206, {
        "content-type": MIME[path.extname(file)] || "application/octet-stream",
        "content-range": `bytes ${start}-${end}/${body.length}`,
        "accept-ranges": "bytes",
      })
      .end(body.subarray(start, end + 1));
  }
  res.writeHead(200, { "content-type": MIME[path.extname(file)] || "application/octet-stream", "accept-ranges": "bytes" }).end(body);
});

const SHOTS = [
  { name: "full", query: "installed=0.17.3&versions=0.17.0&video=0.17.0", motion: "system", at: 7 },
  { name: "reduced", query: "installed=0.17.3&versions=0.17.0&video=0.17.0", motion: "reduced" },
  { name: "several", query: "installed=0.18.1&versions=0.18.0,0.17.0&video=0.17.0", motion: "system", at: 7 },
];

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  for (const shot of SHOTS) {
    const context = await browser.newContext({ viewport: { width: 640, height: 700 }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
    const snap = { ...fixture, settings: { ...fixture.settings, theme, motion: shot.motion } };
    await context.addInitScript((snap) => {
      let callbacks = 0;
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "whats-new" }, currentWebview: { windowLabel: "whats-new", label: "whats-new" } },
        transformCallback: () => ++callbacks,
        invoke: async (cmd) => (cmd === "get_snapshot" ? snap : null),
      };
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
    }, snap);
    const page = await context.newPage();
    page.on("pageerror", (e) => console.log("pageerror:", e.message));
    page.on("console", (m) => m.type() === "error" && console.log("console:", m.text()));
    await page.goto(`${base}/index.html?view=whats-new&${shot.query}`);
    // The window around the card is transparent; show it over the desktop colour.
    await page.addStyleTag({ content: "html{background:#191612 !important}" });
    await page.waitForSelector(".berth-wn-list article");
    await page.waitForFunction(() => document.querySelector("video")?.readyState >= 2);
    if (shot.at !== undefined)
      await page.evaluate(
        (at) =>
          new Promise((resolve) => {
            const video = document.querySelector("video");
            video.pause();
            video.addEventListener("seeked", resolve, { once: true });
            video.currentTime = at;
          }),
        shot.at,
      );
    await page.evaluate(() => document.fonts.ready);
    const file = path.join(outDir, `whats-new-${shot.name}-${theme}.png`);
    await page.screenshot({ path: file });
    console.log(file);
    await context.close();
  }
  await browser.close();
  server.close();
})();
