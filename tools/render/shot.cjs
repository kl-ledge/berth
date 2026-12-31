// Renders a built widget view with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/shot.cjs <outDir> [theme=dark|light] [pct=100] [kind=clock] [state]
// A widget of examples/widgets, by its folder, runs in its frame; it and a kind Berth does not know, such as `notes`,
// are drawn from 1×1 to 4×4.
// `state` for weather: unset (default), loading, ready, stale, unavailable (the mockup's values);
// for music: playing (default), paused, noart, empty, long;
// for aircraft: ready (default), empty, unset, loading, unavailable (the mockup's values);
// for system: ready (default), loading;
// for lol: profile (default; Joueur1, solo Émeraude IV, client open), apex (Grand Maître, client closed
// since the day before), unset, queue, champSelect, inGame, ended. Fake data only; `send("image")` answers null, so champions show initials.
// for mercedes (the mockup's values, from mercedes.cjs): charging (default; 72 %, 10,4 kW, full at 10:49),
// done (limit 80), unplugged, stale (read 3 h ago), low (15 %, unplugged), full (100 %, charging), unset, waiting,
// unreachable (waiting after a failed reading), reauth,
// preheat-on, preheat-sending, preheat-failed (charging, with the preheat button in that look).
// for ledge (from ledge.cjs; fake sessions): waiting (default; Nova 4 min and Iris 12 min wait, Otto and Max work, Lu idles),
// calm (nobody waits), long (two 120-character questions), one (one long wait, 14 others),
// crowd (15 sessions, nobody waits), resting (one idle session), empty, offline, absent;
// for ledge-missions (from missions.cjs; the mockup's missions): waiting (default; 3 à toi, 2 en attente, 4 en cours,
// 5 livrées), calm (nobody waits for you), crowd (7 à toi, 3 en attente, 12 en cours, a 300-character title), one
// (one waits for you), permission (an authorisation without a tool, « d’ops-lead »), long (120-character titles and texts),
// waits (only waiting missions), empty (nothing open, 2 delivered), none (nothing at all), partial (board read in part),
// loading (before the first value), offline, outdated, stopped, unreachable, absent.
const path = require("path");
const fs = require("fs");
const { chromium } = require("playwright");
const { MERCEDES } = require("./mercedes.cjs");
const { LEDGE } = require("./ledge.cjs");
const { MISSIONS } = require("./missions.cjs");

const http = require("http");
const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const builtInSizes = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/built-in-sizes.json"), "utf8"));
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
const lolState = kind === "lol" ? stateArg || "profile" : null;
const lolGame = (championId, champion, queueId, durationS, kills, deaths, assists, csPerMin, win) => ({
  championId,
  champion,
  queueId,
  durationS,
  kills,
  deaths,
  assists,
  csPerMin,
  win,
});
// Made-up games with champions of crates/berth-core/tests/fixtures/lol/champions.json.
const lolGames = [
  lolGame(136, "Aurelion Sol", 420, 1874, 7, 3, 12, 7.4, true),
  lolGame(84, "Akali", 420, 1512, 4, 6, 3, 6.1, false),
  lolGame(40, "Janna", 420, 2203, 1, 2, 21, 1.2, true),
  lolGame(246, "Qiyana", 420, 1690, 11, 4, 5, 6.8, true),
  lolGame(53, "Blitzcrank", 420, 1355, 0, 7, 9, 0.9, false),
];
const lolResults = [true, false, true, true, false, true, true, false, false, true, true, true, false, true, false, true, false, true, true, false];
const lolRecent = { wins: 12, losses: 8, kda: 3.21, csPerMin: 5.4, results: lolResults };
const lolNone = { rank: null, recent: { wins: 0, losses: 0, kda: null, csPerMin: null, results: [] }, games: [] };
const lolProfile = {
  state: "profile",
  player: "Joueur1",
  // The fixed clock below is 14:32 on 6 December 2026: read ten minutes ago.
  seenAt: new Date(2026, 11, 6, 14, 22, 0).getTime(),
  live: true,
  solo: { rank: { tier: "EMERALD", division: "IV", lp: 64, provisional: false }, recent: lolRecent, games: lolGames },
  flex: lolNone,
  all: { rank: null, recent: lolRecent, games: lolGames },
};
const LOL = {
  profile: lolProfile,
  apex: {
    ...lolProfile,
    live: false,
    seenAt: new Date(2026, 11, 5, 22, 47, 0).getTime(),
    solo: { ...lolProfile.solo, rank: { tier: "GRANDMASTER", division: null, lp: 412, provisional: false } },
  },
  unset: { state: "unset", player: null, seenAt: null, live: false, solo: lolNone, flex: lolNone, all: lolNone },
  queue: {
    ...lolProfile,
    state: "queue",
    queue: { queueId: 400, champSelect: false, elapsedS: 84, estimatedS: 105, roles: ["MIDDLE", "TOP"] },
  },
  champSelect: {
    ...lolProfile,
    state: "queue",
    queue: { queueId: 400, champSelect: true, elapsedS: null, estimatedS: null, roles: ["MIDDLE", "TOP"] },
  },
  inGame: {
    ...lolProfile,
    state: "inGame",
    inGame: {
      championId: 136,
      champion: "Aurelion Sol",
      queueId: 400,
      gameMode: "CLASSIC",
      gameTimeS: 1245,
      level: 11,
      kills: 6,
      deaths: 2,
      assists: 8,
      cs: 148,
      vision: 19,
      allyKills: 14,
      enemyKills: 11,
      items: [6655, 3089, 3020],
    },
  },
  ended: {
    ...lolProfile,
    state: "ended",
    ended: {
      win: true,
      queueId: 420,
      gameMode: "CLASSIC",
      championId: 136,
      champion: "Aurelion Sol",
      durationS: 1860,
      kills: 8,
      deaths: 2,
      assists: 11,
      cs: 192,
      vision: 24,
      items: [6655, 3089, 3020],
      lpDelta: 22,
      rankAfter: { tier: "EMERALD", division: "IV", lp: 86, provisional: false },
    },
  },
};
if (lolState && !(lolState in LOL)) throw new Error(`unknown lol state ${lolState}`);
const mercedesState = kind === "mercedes" ? stateArg || "charging" : null;
if (mercedesState && !(mercedesState in MERCEDES)) throw new Error(`unknown mercedes state ${mercedesState}`);
const ledgeState = kind === "ledge" ? stateArg || "waiting" : null;
if (ledgeState && !(ledgeState in LEDGE)) throw new Error(`unknown ledge state ${ledgeState}`);
const missionsState = kind === "ledge-missions" ? stateArg || "waiting" : null;
if (missionsState && !(missionsState in MISSIONS)) throw new Error(`unknown ledge-missions state ${missionsState}`);
fs.mkdirSync(outDir, { recursive: true });

// Berth's own widgets at the sizes the core allows them; any other kind (« Widget indisponible ») at larger ones too.
const NAMES = { "1x1": "small", "2x1": "wide", "2x2": "large" };
const sizes = builtInSizes[kind] ?? [...Object.keys(NAMES), "1x4", "4x2", "4x4"];

// An example widget: listed as Rust lists an installed one, and its files served as external/serve.rs does.
const example = path.join(root, "examples/widgets", kind);
const isExample = fs.existsSync(path.join(example, "widget.json"));
function listed() {
  const {
    id,
    name,
    description,
    version,
    author,
    icon,
    settings,
    note = null,
  } = JSON.parse(fs.readFileSync(path.join(example, "widget.json"), "utf8"));
  const values = Object.fromEntries(settings.map((setting) => [setting.id, setting.default]));
  const withMenu = settings.map((setting) => ({ menu: false, ...setting }));
  const shown = { sizes, sizeRange: null, settings: withMenu, hidden: [], note, values, given: values };
  return { id, name, description, version, author, icon, ...shown, error: null, revision: 1, bar: null };
}
function frameFile(name) {
  if (name === "/") return path.join(root, "apps/berth/src-tauri/frame/frame.html");
  if (name === "/__berth/fade.css" || name === "/__berth/bare.css") return path.join(root, "apps/berth/src/styles", path.basename(name));
  if (name.startsWith("/__berth/")) return path.join(root, "apps/berth/src-tauri/frame", path.basename(name));
  return path.join(example, name);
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
  for (const size of sizes) {
    const widgets = { ...fixture.widgets };
    if (aircraftState) widgets.aircraft = AIRCRAFT[aircraftState];
    if (systemState) widgets.system = SYSTEM[systemState];
    if (lolState) widgets.lol = LOL[lolState];
    if (mercedesState) widgets.mercedes = MERCEDES[mercedesState];
    if (ledgeState) widgets.ledge = LEDGE[ledgeState];
    if (missionsState) widgets["ledge-missions"] = MISSIONS[missionsState];
    const snapshot = {
      ...fixture,
      settings: { ...fixture.settings, widgetPct: Number(pct) },
      weather: WEATHER[weatherState],
      media: MUSIC[musicState],
      widgets,
      external: isExample ? [listed()] : fixture.external,
      tiles: [{ id: 1, kind, size, sizes, canGrow: sizes, resizable: true }],
    };
    const [cols, rows] = size.split("x").map(Number);
    const [w, h] = [cols * 156 - 14, rows * 164 - 14];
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
          metadata: { currentWindow: { label: "widget-1" }, currentWebview: { windowLabel: "widget-1", label: "widget-1" } },
          transformCallback: () => ++callbacks,
          invoke: async (cmd, args) => {
            if (cmd === "get_snapshot") return snap;
            if (cmd === "media_art") return args && args.id === snap.media?.artId ? art : null;
            // A source's `image` action has no image to give in a render.
            if (cmd === "widget_action") return null;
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
    // The frame's origin is opaque: its modules and fonts load only with this header, as Rust sends it.
    await page.route(`http://berth-widget.${kind}-widget.localhost/**`, (route) => {
      const file = frameFile(new URL(route.request().url()).pathname);
      return route.fulfill({ path: file, contentType: MIME[path.extname(file)], headers: { "access-control-allow-origin": "*" } });
    });
    await page.goto(`${base}/index.html?view=widget&id=1`);
    await page.addStyleTag({ content: "html{background:#191612 !important}" });
    await page.waitForSelector(".berth-tile");
    await page.evaluate(() => document.fonts.ready);
    if (isExample) {
      const tile = page.frameLocator("iframe").locator("#tile");
      await tile.locator("*").first().waitFor({ state: "attached" });
      const cut = await tile.evaluate(async (el) => {
        await document.fonts.ready;
        return el.scrollWidth > el.clientWidth || el.scrollHeight > el.clientHeight;
      });
      if (cut) console.log(`${size}: the view is larger than its tile, and cut`);
    }
    const state =
      kind === "weather"
        ? `-${weatherState}`
        : kind === "music"
          ? `-${musicState}`
          : aircraftState
            ? `-${aircraftState}`
            : systemState
              ? `-${systemState}`
              : lolState
                ? `-${lolState}`
                : mercedesState
                  ? `-${mercedesState}`
                  : ledgeState
                    ? `-${ledgeState}`
                    : missionsState
                      ? `-${missionsState}`
                      : "";
    const file = path.join(outDir, `${kind}${state}-${NAMES[size] ?? size}-${theme}-${pct}.png`);
    await page.screenshot({ path: file });
    console.log(file);
    await context.close();
  }
  await browser.close();
  server.close();
})();
