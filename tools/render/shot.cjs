// Renders a built widget view with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/shot.cjs <outDir> [theme=dark|light] [pct=100] [kind=clock] [state]
// `state` for weather: unset (default), loading, ready, stale, unavailable (the mockup's values);
// for music: playing (default), paused, noart, empty, long;
// for aircraft: ready (default), empty, unset, loading, unavailable (the mockup's values);
// for system: ready (default), loading;
// for lol: no state yet, the tile shows its empty (unset) state.
const path = require("path");
const fs = require("fs");
const { chromium } = require("playwright");

const http = require("http");
const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark", pct = "100", kind = "clock", stateArg] = process.argv.slice(2);
if (!outDir) throw new Error("usage: shot.cjs <outDir> [theme] [pct] [kind] [state]");
const weatherState = kind === "weather" ? stateArg || "unset" : "unset";
const musicState = kind === "music" ? stateArg || "playing" : "empty";

const day = (weekday, min, max, sky) => ({ weekday, min, max, sky });
const forecast = {
  temperature: 12,
  sky: "partlyCloudy",
  todayMin: 7,
  todayMax: 13,
  days: [day(0, 6, 11, "rain"), day(1, 4, 9, "cloudy"), day(2, 5, 10, "showers"), day(3, 7, 13, "clear"), day(4, 8, 14, "fog")],
  fetchedAtMs: 0,
};
const WEATHER = {
  unset: { state: "unset" },
  loading: { state: "loading", place: "Paris" },
  ready: { state: "ready", place: "Paris", forecast, stale: false },
  stale: { state: "ready", place: "Paris", forecast, stale: true },
  unavailable: { state: "unavailable", place: "Paris" },
};
if (!WEATHER[weatherState]) throw new Error(`unknown weather state ${weatherState}`);

// A stand-in cover: a warm gradient with a disc, as an SVG data URL.
const cover =
  "data:image/svg+xml;base64," +
  Buffer.from(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">' +
      '<stop offset="0" stop-color="#7a2f24"/><stop offset="1" stop-color="#e0a458"/></linearGradient></defs>' +
      '<rect width="100" height="100" fill="url(#g)"/><circle cx="50" cy="50" r="26" fill="#1c1712" opacity=".85"/>' +
      '<circle cx="50" cy="50" r="5" fill="#e0a458"/></svg>',
  ).toString("base64");
const track = { title: "Teardrop", artist: "Massive Attack", playing: true, positionMs: 114_000, durationMs: 300_000, artId: "cover-1" };
const MUSIC = {
  playing: track,
  paused: { ...track, playing: false },
  noart: { ...track, artId: null },
  empty: null,
  long: {
    ...track,
    title: "Une piste au titre beaucoup trop long pour tenir sur une seule ligne",
    artist: "Un ensemble au nom lui aussi très long, featuring quelqu'un",
  },
};
if (!(musicState in MUSIC)) throw new Error(`unknown music state ${musicState}`);
const aircraftState = kind === "aircraft" ? stateArg || "ready" : null;
const plane = (callsign, airline, origin, destination, altitudeM, speedKmh, track, distanceKm, bearing) => ({
  callsign,
  airline,
  origin,
  destination,
  altitudeM,
  speedKmh,
  track,
  distanceKm,
  bearing,
});
const AIRCRAFT = {
  ready: {
    state: "ready",
    radiusKm: 10,
    total: 4,
    aircraft: [
      plane("BAW876", "British Airways", "Bruxelles", "Londres", 11300, 880, 105, 2.4, 40),
      plane("RYR4TK", "Ryanair", "Beauvais", "Dublin", 3650, 620, 250, 6.1, 200),
      plane("EJU52QP", "easyJet", null, null, 1900, 480, 75, 8.7, 300),
      plane("DLH9AC", "Lufthansa", "Francfort", "Londres", 10650, 840, 290, 9.4, 120),
    ],
  },
  empty: { state: "ready", radiusKm: 10, total: 0, aircraft: [] },
  unset: { state: "unset" },
  loading: { state: "loading" },
  // The fixed clock below is 14:32 on 6 December 2026; the retry is a minute later.
  unavailable: { state: "unavailable", retryAtMs: new Date(2026, 11, 6, 14, 33, 0).getTime() },
};
if (aircraftState && !(aircraftState in AIRCRAFT)) throw new Error(`unknown aircraft state ${aircraftState}`);
const systemState = kind === "system" ? stateArg || "ready" : null;
const GO = 1_000_000_000;
const SYSTEM = {
  ready: {
    cpu: 34,
    cpuHistory: [18, 22, 26, 24, 30, 38, 32, 29, 35, 42, 36, 34],
    gpu: 62,
    gpuHistory: [12, 16, 28, 45, 58, 64, 52, 60, 68, 55, 60, 62],
    memUsed: 19.5 * GO,
    memTotal: 32 * GO,
    disks: [
      { root: "C:", free: 43 * GO, total: 100 * GO },
      { root: "D:", free: 800 * GO, total: 1000 * GO },
    ],
  },
  loading: {
    cpu: null,
    cpuHistory: [],
    gpu: null,
    gpuHistory: [],
    memUsed: 19.5 * GO,
    memTotal: 32 * GO,
    disks: [
      { root: "C:", free: 43 * GO, total: 100 * GO },
      { root: "D:", free: 800 * GO, total: 1000 * GO },
    ],
  },
};
if (systemState && !(systemState in SYSTEM)) throw new Error(`unknown system state ${systemState}`);
fs.mkdirSync(outDir, { recursive: true });

const SIZES = { small: [142, 150], wide: [298, 150], large: [298, 314] };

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
  for (const size of ["small", "wide", "large"]) {
    const widgets = { ...fixture.widgets };
    if (aircraftState) widgets.aircraft = AIRCRAFT[aircraftState];
    if (systemState) widgets.system = SYSTEM[systemState];
    const snapshot = {
      ...fixture,
      settings: { ...fixture.settings, widgetPct: Number(pct) },
      weather: WEATHER[weatherState],
      media: MUSIC[musicState],
      widgets,
      tiles: [{ id: 1, kind, size, canGrow: ["small", "wide", "large"] }],
    };
    const [w, h] = SIZES[size];
    const scale = Number(pct) / 100;
    const context = await browser.newContext({
      viewport: { width: Math.round((w + 20) * scale), height: Math.round((h + 28) * scale) },
      deviceScaleFactor: 2,
      colorScheme: theme,
      locale: "fr-FR",
    });
    await context.addInitScript(
      ({ snap, art }) => {
        let callbacks = 0;
        window.__TAURI_INTERNALS__ = {
          transformCallback: () => ++callbacks,
          invoke: async (cmd, args) => {
            if (cmd === "get_snapshot") return snap;
            if (cmd === "media_art") return args && args.id === snap.media?.artId ? art : null;
            return 0;
          },
        };
        window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
        // Fixed time so the render matches the mockup: Sunday 6 December, 14:32.
        const fixed = new Date(2026, 11, 6, 14, 32, 0).getTime();
        const RealDate = Date;
        window.Date = class extends RealDate {
          constructor(...args) {
            if (args.length === 0) super(fixed);
            else super(...args);
          }
          static now() {
            return fixed;
          }
        };
      },
      { snap: snapshot, art: cover },
    );
    const page = await context.newPage();
    page.on("console", (m) => console.log("console:", m.text()));
    page.on("pageerror", (e) => console.log("pageerror:", e.message));
    await page.goto(`${base}/index.html?view=widget&id=1`);
    await page.addStyleTag({ content: "html{background:#191612 !important}" });
    await page.waitForSelector(".berth-tile");
    await page.evaluate(() => document.fonts.ready);
    const state =
      kind === "weather"
        ? `-${weatherState}`
        : kind === "music"
          ? `-${musicState}`
          : aircraftState
            ? `-${aircraftState}`
            : systemState
              ? `-${systemState}`
              : "";
    const file = path.join(outDir, `${kind}${state}-${size}-${theme}-${pct}.png`);
    await page.screenshot({ path: file });
    console.log(file);
    await context.close();
  }
  await browser.close();
  server.close();
})();
