// Renders the built settings window with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/settings.cjs <outDir> [theme=dark|light]
// One image per page, plus the Widgets page scrolled to its gallery, the Weather page with search
// results, the Aircraft page with the house's position entered,
// the General page with Alt+Space taken by another application, the Windows page with
// two placement shortcuts taken, and the About page at each step of an update, then with its
// credits unfolded. Fails if the About page scrolls while its credits are folded.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark"] = process.argv.slice(2);
if (!outDir) throw new Error("usage: settings.cjs <outDir> [theme]");
fs.mkdirSync(outDir, { recursive: true });

const place = (name, region) => ({ name, region, latitude: 0, longitude: 0 });
const results = [
  place("Paris", "Île-de-France"),
  place("Paris", "Texas"),
  place("Paris", "Tennessee"),
  place("Paris", "Ontario"),
  place("Paris", "Kentucky"),
];
const snapshot = { ...fixture, settings: { ...fixture.settings, place: place("Paris", "Île-de-France") } };

const MIME = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".woff": "font/woff" };
const dist = path.join(root, "apps/berth/dist");
const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  const file = path.join(dist, name === "/" ? "index.html" : name);
  if (!file.startsWith(dist) || !fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": MIME[path.extname(file)] || "application/octet-stream" }).end(fs.readFileSync(file));
});

const SHOTS = [
  { name: "appearance", page: "appearance" },
  { name: "topbar", page: "topbar" },
  { name: "dock", page: "dock" },
  { name: "widgets", page: "widgets" },
  { name: "windows", page: "windows" },
  { name: "windows-taken", page: "windows", taken: ["leftHalf", "rightHalf"] },
  { name: "weather", page: "weather" },
  { name: "weather-search", page: "weather", search: "Paris" },
  { name: "aircraft", page: "aircraft" },
  {
    name: "aircraft-house",
    page: "aircraft",
    aircraft: { followWeather: false, position: { latitude: 48.8566, longitude: 2.3522 }, radiusKm: 10, hasKey: false },
  },
  { name: "lol", page: "lol" },
  { name: "widgets-gallery", page: "widgets", scroll: true },
  { name: "general", page: "general" },
  { name: "general-taken", page: "general", hotkey: "taken" },
  { name: "about", page: "about" },
  { name: "about-up-to-date", page: "about", update: { state: "upToDate" } },
  { name: "about-downloading", page: "about", update: { state: "downloading", version: "0.11.0" } },
  { name: "about-ready", page: "about", update: { state: "ready", version: "0.11.0" } },
  { name: "about-failed", page: "about", update: { state: "failed" } },
  { name: "about-credits", page: "about", credits: true },
];

const snapshotFor = (shot) => {
  if (shot.aircraft) return { ...snapshot, settings: { ...snapshot.settings, aircraft: shot.aircraft } };
  if (shot.hotkey) return { ...snapshot, search: { ...snapshot.search, hotkey: shot.hotkey } };
  if (shot.update) return { ...snapshot, update: shot.update };
  if (shot.taken) return { ...snapshot, windows: { taken: shot.taken } };
  return snapshot;
};

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  for (const shot of SHOTS) {
    const context = await browser.newContext({ viewport: { width: 780, height: 500 }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
    await context.addInitScript(
      ({ snap, results }) => {
        let callbacks = 0;
        window.__TAURI_INTERNALS__ = {
          transformCallback: () => ++callbacks,
          invoke: async (cmd, args) => {
            if (cmd === "get_snapshot") return snap;
            if (cmd === "weather_search") return args.query.startsWith("Pa") ? results : [];
            if (cmd === "widget_add") throw "noRoom";
            return null;
          },
        };
        window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
      },
      { snap: snapshotFor(shot), results },
    );
    const page = await context.newPage();
    page.on("pageerror", (e) => console.log("pageerror:", e.message));
    await page.goto(`${base}/index.html?view=settings&page=${shot.page}`);
    // The window around the card is transparent; show it over the desktop colour.
    await page.addStyleTag({ content: "html{background:#191612 !important}" });
    await page.waitForSelector(".berth-set-head h1");
    if (shot.search) {
      await page.fill(".berth-field", shot.search);
      await page.waitForSelector(".berth-city-results button");
    }
    if (shot.scroll) {
      await page.click(".berth-add-row:nth-child(2) .berth-small:last-child");
      await page.waitForSelector(".berth-no-room:not(:empty)");
      await page.evaluate(() => document.querySelector(".berth-set-body").scrollTo(0, 10000));
      await page.mouse.move(0, 0);
    }
    await page.evaluate(() => document.fonts.ready);
    if (shot.credits) {
      await page.click(".berth-fold summary");
      await page.evaluate(() => document.querySelector(".berth-set-body").scrollTo(0, 10000));
      await page.mouse.move(0, 0);
    } else if (shot.page === "about") {
      const overflow = await page.evaluate(() => {
        const body = document.querySelector(".berth-set-body");
        return body.scrollHeight - body.clientHeight;
      });
      if (overflow > 0) throw new Error(`${shot.name}: the page overflows by ${overflow} px`);
    }
    const file = path.join(outDir, `settings-${shot.name}-${theme}.png`);
    await page.screenshot({ path: file });
    console.log(file);
    await context.close();
  }
  await browser.close();
  server.close();
})();
