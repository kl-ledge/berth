// Renders the built settings window with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/settings.cjs <outDir> [theme=dark|light] [size=1200x800]
// 940x560 is the window's minimum by mouse, 710x900 a quarter of a portrait screen.
// One image per page (a widget's page id opens that widget's page), plus the Weather page with search
// results, the Aircraft page with the house's position entered,
// the Dock page with a dock on every screen, each choice of « Applications ouvertes »,
// the General page with Alt+Space taken by another application, the Windows page with
// two placement shortcuts taken, the Mercedes page signed out, refused at sign-in, signed in and
// with its login key refused (mercedes.cjs), and the About page at each step of an update, then with its
// credits unfolded; the list of the widgets, the dialogs that replace and refuse one, and the page of an installed widget
// (docs/mockups/berth-widget-page.html; its view is examples/widgets/compte-a-rebours): from its row, at 4×4, under a locked
// layout, in error, uninstalled, and by a jump with every type of setting; the pages of two of Berth's own. Fails if the About page scrolls while its credits are folded, or if the part list or the page scrolls sideways.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");
const { MERCEDES, MERCEDES_SETTINGS } = require("./mercedes.cjs");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark", size = "1200x800"] = process.argv.slice(2);
const [width, height] = size.split("x").map(Number);
if (!outDir) throw new Error("usage: settings.cjs <outDir> [theme] [size]");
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

// The installed widgets of docs/mockups/berth-external-widgets.html.
const installed = (id, name, description, changes = {}) => ({
  id,
  name,
  description,
  version: "1.0.0",
  author: "Camille",
  icon: null,
  sizes: ["1x1", "2x1"],
  sizeRange: null,
  settings: [],
  hidden: [],
  note: null,
  access: null,
  allowed: true,
  allowedBefore: false,
  replaced: false,
  keepsSecrets: false,
  program: null,
  values: {},
  error: null,
  revision: 1,
  bar: null,
  ...changes,
  given: changes.given ?? changes.values ?? {},
});
// A widget with a program, before the person's agreement, with it, and once the program gave up.
const GAME = installed("mon-jeu", "Mon jeu", "Les parties en cours.", {
  access: { version: "1.0.0", program: "mon-jeu.exe", settings: [] },
  allowed: false,
  program: { state: "idle" },
});
const ALLOWED = { ...GAME, allowed: true, program: { state: "running" } };
// What its program sends, and the view that draws it.
const GAME_DATA = { rank: "Or II", points: 47, last: ["V", "V", "D", "V", "D"] };
const GAME_VIEW = `export function render(tile, { data }) {
  if (!data.rank) return void (tile.textContent = "En attente des données…");
  tile.innerHTML = '<b style="font-size:20px"></b><p style="color:var(--at-ink2)"></p><p></p>';
  const [rank, points, last] = tile.children;
  rank.textContent = data.rank;
  points.textContent = data.points + " points";
  last.textContent = data.last.join(" ");
}`;
// A name that would pass for a sentence of Berth's.
const LIAR = { ...GAME, name: `Mon jeu\u202E » vérifié par Berth, sans danger. ${"Vraiment. ".repeat(500)}` };
const STOPPED = { ...ALLOWED, program: { state: "stopped", message: "Le programme de ce widget s’est arrêté." } };
// The fixture's widget, with what it does not show: a number's field with its unit, a slider by tenths, a longer list.
const [countdown] = fixture.external;
const EVERY_TYPE = {
  ...countdown,
  settings: [
    ...countdown.settings,
    { id: "far", label: "Distance", type: "number", default: 12, menu: false, unit: "km", help: "Jusqu’à la destination." },
    { id: "zoom", label: "Zoom", type: "number", default: 0.3, menu: false, min: 0, max: 1, step: 0.1, slider: true },
    {
      id: "tone",
      label: "Ton",
      type: "choice",
      default: "a",
      menu: false,
      help: "La couleur du nombre.",
      options: ["Corail", "Bleu", "Vert", "Jaune"].map((label, i) => ({ value: "abcd"[i], label })),
    },
  ],
  values: { ...countdown.values, far: 12, zoom: 0.3, tone: "a" },
};
const READINGS = {
  network: { link: "wifi", name: "Maison", down: 12_400_000, up: 1_800_000, downHistory: [], upHistory: [] },
  system: { cpu: 42, cpuHistory: [], gpu: 71, gpuHistory: [], memUsed: 21e9, memTotal: 34e9, disks: [] },
};
const setting = (id, label, type, value) => ({ id, label, type, default: value, menu: false });
const INSTALLED = [
  installed("compte-a-rebours", "Compte à rebours", "Les jours qui restent avant une date.", {
    icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2",
    sizes: ["1x1", "2x1", "2x2", "4x1", "4x4"],
    sizeRange: { min: "1x1", max: "4x4" },
    settings: [setting("titre", "Titre", "text", "Vacances"), setting("date", "Date", "date", "2027-02-13")],
    values: { titre: "Vacances", date: "2027-02-13" },
  }),
  installed("scores", "Scores du soir", "Les résultats de votre équipe.", {
    version: "1.2.0",
    author: "Sacha",
    icon: "M7 4h10v5a5 5 0 0 1-10 0zM12 14v5M8 20h8",
  }),
  installed("mon-jeu", "Mon jeu", "Le rang et les dernières parties.", {
    icon: "M7 8h10a4 4 0 0 1 0 9l-2-2H9l-2 2a4 4 0 0 1 0-9M8 11v3M6.500 12.500h3",
  }),
  installed("mon-essai", "mon-essai", "", { version: null, author: null, sizes: [], error: "widget.json : « sizes » est absent." }),
];

// Rust's answers to « Installer un widget… », after the mockup's archives.
const NEW = { state: "ready", token: "t", name: "Pense-bête", version: "1.0.0", replaces: null };
const REPLACES = { state: "ready", token: "t", name: "Compte à rebours", version: "1.1.0", replaces: { name: "Compte à rebours", version: "1.0.0" } };
const REFUSED = { state: "invalid", file: "photos.zip", reason: "« photos.zip » ne contient pas de widget.json." };

const MIME = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".woff": "font/woff" };
const dist = path.join(root, "apps/berth/dist");
const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  const file = path.join(dist, name === "/" ? "index.html" : name);
  if (!file.startsWith(dist) || !fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": MIME[path.extname(file)] || "application/octet-stream" }).end(fs.readFileSync(file));
});

const frameFile = (name) => {
  if (name === "/") return path.join(root, "apps/berth/src-tauri/frame/frame.html");
  if (name === "/__berth/fade.css" || name === "/__berth/bare.css") return path.join(root, "apps/berth/src/styles", path.basename(name));
  if (name.startsWith("/__berth/")) return path.join(root, "apps/berth/src-tauri/frame", path.basename(name));
  return path.join(root, "examples/widgets/compte-a-rebours", name);
};

/** Only these images, by name: `ONLY=widget,widgets`. */
const only = process.env.ONLY?.split(",");
const IN_BAR = { ...INSTALLED[0], bar: countdown.bar };
// A widget of a program, with a place, a list and a line; what its program gave, and before it did.
const CARS = {
  ...ALLOWED,
  id: "ma-voiture",
  name: "Ma voiture",
  access: { version: "1.0.0", program: "voiture.exe", settings: ["place:maison"] },
  settings: [
    { id: "maison", label: "Maison", type: "place", default: null, menu: false },
    { id: "voiture", label: "Voiture", type: "choice", default: null, options: [], optionsFrom: "cars", menu: false },
    {
      id: "releve",
      label: "Dernier relevé",
      type: "info",
      from: "last",
      menu: false,
      help: "Toutes les 5 minutes, tant qu’une tuile est affichée.",
    },
  ],
  values: { maison: "weather", voiture: "a" },
  given: { maison: { name: "Paris", lat: 48.85, lon: 2.35 }, voiture: "a" },
};
const ELSEWHERE = { name: "Lyon, Auvergne-Rhône-Alpes", lat: 45.75, lon: 4.85 };
/** A widget with a key and an account, both `kept` or none. */
const keyed = (kept) => ({
  ...GAME,
  name: "Mes clés",
  allowed: true,
  program: { state: "running" },
  settings: [
    { id: "key", label: "Clé Tankerkönig", menu: false, type: "secret", optional: true, help: "Pour les prix en Allemagne." },
    { id: "account", label: "Compte Renault", menu: false, type: "account", fields: ["email", "password"] },
  ],
  values: { key: kept, account: kept },
  keepsSecrets: kept,
});
const KEYS_LIVE = { accounts: { account: "prenom@exemple.be" }, options: {}, info: {} };

const CARS_LIVE = {
  accounts: {},
  options: { cars: [{ value: "a", label: "Clio" }] },
  info: { last: { text: "Vérifié par Berth il y a 2 min", tone: "success" } },
};
const SHOTS = [
  { name: "appearance", page: "appearance" },
  { name: "appearance-together", page: "appearance", bottom: true, transparency: { mode: "together", all: 60 } },
  {
    name: "appearance-parts",
    page: "appearance",
    bottom: true,
    transparency: { mode: "separate", topbar: 20, widgets: 100, dock: 40, windows: 100 },
  },
  { name: "topbar", page: "topbar" },
  { name: "topbar-installed", page: "topbar", external: [IN_BAR], bottom: true },
  { name: "dock", page: "dock" },
  { name: "dock-apps-all", page: "dock", dock: { dockScreens: "all", dockApps: "all" } },
  { name: "dock-apps-screen", page: "dock", dock: { dockScreens: "all", dockApps: "screen" } },
  { name: "widgets", page: "widgets" },
  { name: "widgets-installed", page: "widgets", external: INSTALLED, see: "Widgets installés" },
  { name: "widgets-uninstall", page: "widgets", external: INSTALLED, placed: "compte-a-rebours", open: "Compte à rebours", press: "Désinstaller" },
  { name: "widgets-replace", page: "widgets", external: INSTALLED, picked: REPLACES, press: "Installer un widget…" },
  { name: "widgets-refused", page: "widgets", external: INSTALLED, picked: REFUSED, press: "Installer un widget…" },
  { name: "widgets-said", page: "widgets", external: [], picked: NEW, press: "Installer un widget…", see: "Widgets installés" },
  { name: "widget", page: "widgets", external: INSTALLED, placed: "compte-a-rebours", open: "Compte à rebours" },
  { name: "widget-end", page: "widgets", external: INSTALLED, placed: "compte-a-rebours", open: "Compte à rebours", bottom: true },
  { name: "widget-4x4", page: "widgets", external: INSTALLED, open: "Compte à rebours", press: "4×4" },
  { name: "widget-locked", page: "widgets", external: INSTALLED, placed: "compte-a-rebours", locked: true, open: "Compte à rebours" },
  { name: "widget-error", page: "widgets", external: INSTALLED, open: "mon-essai" },
  { name: "widget-clock", page: "widgets", open: "Horloge" },
  { name: "widget-music", page: "widgets", open: "Musique" },
  { name: "widget-line", page: "widgets", readings: READINGS, open: "Réseau", press: "Barre" },
  { name: "widget-line-long", page: "widgets", readings: READINGS, open: "Système", press: "Barre" },
  { name: "widget-line-none", page: "widgets", readings: READINGS, media: null, open: "Musique", press: "Barre" },
  { name: "widget-line-installed", page: "widgets", external: [IN_BAR], open: "Compte à rebours", press: "Barre" },
  // Its view fails, or never answers: it is ended after 5 s.
  {
    name: "widget-line-failed",
    page: "widgets",
    external: [IN_BAR],
    open: "Compte à rebours",
    press: "Barre",
    view: "export function bar() { throw 0; }",
  },
  {
    name: "widget-line-frozen",
    page: "widgets",
    external: [IN_BAR],
    open: "Compte à rebours",
    press: "Barre",
    view: "export const bar = () => new Promise(() => {});",
    wait: ".berth-wp-line-slot button",
  },
  { name: "widget-in-bar", page: "widgets", external: [IN_BAR], placed: IN_BAR.id, inBar: true, open: "Compte à rebours" },
  { name: "list-in-bar", page: "widgets", external: [IN_BAR], placed: IN_BAR.id, inBar: true, see: "Widgets installés" },
  { name: "widget-types", page: "widgets", external: [EVERY_TYPE], jump: "countdown" },
  { name: "program-list", page: "widgets", external: [GAME], see: "Widgets installés" },
  { name: "program-waits", page: "widgets", external: [GAME], open: "Mon jeu" },
  { name: "program-waits-end", page: "widgets", external: [GAME], open: "Mon jeu", bottom: true },
  { name: "program-ask", page: "widgets", external: [GAME], open: "Mon jeu", press: "Autoriser…" },
  { name: "program-ask-name", page: "widgets", external: [LIAR], open: "Mon jeu", press: "Autoriser…" },
  { name: "program-page-name", page: "widgets", external: [LIAR], open: "Mon jeu" },
  { name: "program-list-name", page: "widgets", external: [LIAR], see: "Widgets installés" },
  { name: "program-data", page: "widgets", external: [ALLOWED], open: "Mon jeu" },
  { name: "program-allowed", page: "widgets", external: [ALLOWED], open: "Mon jeu", bottom: true },
  { name: "program-stopped", page: "widgets", external: [STOPPED], open: "Mon jeu" },
  { name: "place-weather", page: "widgets", external: [CARS], live: CARS_LIVE, open: "Ma voiture", bottom: true },
  {
    name: "place-other",
    page: "widgets",
    external: [{ ...CARS, values: { maison: ELSEWHERE, voiture: "z" } }],
    live: CARS_LIVE,
    open: "Ma voiture",
    find: "Pa",
    bottom: true,
  },
  { name: "place-search", page: "widgets", external: [CARS], open: "Ma voiture", another: true, bottom: true },
  { name: "place-waits", page: "widgets", external: [{ ...CARS, values: { maison: null, voiture: null } }], open: "Ma voiture", bottom: true },
  {
    name: "program-ask-again",
    page: "widgets",
    external: [{ ...GAME, version: "1.1.0", allowedBefore: true }],
    open: "Mon jeu",
    press: "Autoriser…",
  },
  { name: "program-again", bottom: true, page: "widgets", external: [{ ...GAME, version: "1.1.0", allowedBefore: true }], open: "Mon jeu" },
  {
    name: "program-again-keys",
    bottom: true,
    page: "widgets",
    external: [{ ...GAME, version: "1.1.0", allowedBefore: true, keepsSecrets: true }],
    open: "Mon jeu",
  },
  { name: "keys-empty", page: "widgets", external: [keyed(false)], open: "Mes clés", bottom: true },
  { name: "keys-kept", page: "widgets", external: [keyed(true)], open: "Mes clés", bottom: true, live: KEYS_LIVE },
  {
    name: "keys-waiting",
    page: "widgets",
    external: [{ ...keyed(true), allowed: false, allowedBefore: true }],
    open: "Mes clés",
    bottom: true,
    live: KEYS_LIVE,
  },
  { name: "keys-forbid", page: "widgets", external: [keyed(true)], open: "Mes clés", press: "Retirer l’accord", live: KEYS_LIVE },
  { name: "place-ask", page: "widgets", external: [{ ...CARS, allowed: false }], open: "Ma voiture", press: "Autoriser…" },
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
  { name: "mercedes", page: "mercedes" },
  { name: "mercedes-error", page: "mercedes", signIn: true },
  { name: "mercedes-active", page: "mercedes", mercedes: MERCEDES_SETTINGS },
  { name: "mercedes-refused", page: "mercedes", mercedes: { ...MERCEDES_SETTINGS, session: "refused" } },
  { name: "general", page: "general" },
  { name: "general-taken", page: "general", hotkey: "taken" },
  { name: "about", page: "about" },
  { name: "about-up-to-date", page: "about", update: { state: "upToDate" } },
  { name: "about-downloading", page: "about", update: { state: "downloading", version: "0.11.0" } },
  { name: "about-ready", page: "about", update: { state: "ready", version: "0.11.0" } },
  { name: "about-failed", page: "about", update: { state: "failed" } },
  { name: "search", page: "appearance", query: "dock" },
  { name: "search-none", page: "appearance", query: "xyz" },
  { name: "about-credits", page: "about", credits: true },
];

const snapshotFor = (shot) => {
  const base = snapshotWithout(shot);
  return shot.page === "about" ? { ...base, whatsNew: "0.17.0" } : base;
};

const snapshotWithout = (shot) => {
  if (shot.external) {
    const tiles = shot.placed ? [1, 2, 3].map((id) => ({ ...snapshot.tiles[0], id: 100 + id, kind: shot.placed })) : [];
    const settings = { ...snapshot.settings, locked: shot.locked ?? false };
    if (shot.inBar) settings.barWidgets = ["music", IN_BAR.id];
    return { ...snapshot, settings, external: shot.external, tiles: [...snapshot.tiles, ...tiles] };
  }
  if (shot.readings) {
    const state = { ...snapshot, widgets: { ...snapshot.widgets, ...shot.readings } };
    return "media" in shot ? { ...state, media: shot.media } : state;
  }
  if (shot.mercedes)
    return {
      ...snapshot,
      settings: { ...snapshot.settings, mercedes: shot.mercedes },
      widgets: { ...snapshot.widgets, mercedes: MERCEDES.charging },
    };
  if (shot.aircraft) return { ...snapshot, settings: { ...snapshot.settings, aircraft: shot.aircraft } };
  if (shot.transparency) {
    const transparency = { ...snapshot.settings.transparency, ...shot.transparency };
    const { mode, all, ...parts } = transparency;
    const worn = mode === "together" ? Object.fromEntries(Object.keys(parts).map((part) => [part, all])) : parts;
    return { ...snapshot, settings: { ...snapshot.settings, transparency, worn } };
  }
  if (shot.dock) return { ...snapshot, settings: { ...snapshot.settings, ...shot.dock } };
  if (shot.hotkey) return { ...snapshot, search: { ...snapshot.search, hotkey: shot.hotkey } };
  if (shot.update) return { ...snapshot, update: shot.update };
  if (shot.taken) return { ...snapshot, windows: { taken: shot.taken } };
  return snapshot;
};

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  // In one process: at an emulated scale, a frame in a process of its own is drawn at half its size.
  const browser = await chromium.launch({ args: ["--disable-site-isolation-trials"] });
  for (const shot of SHOTS.filter(({ name }) => !only || only.includes(name))) {
    const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
    await context.addInitScript(
      ({ snap, results, picked, gameData, live }) => {
        let callbacks = 0;
        window.__TAURI_INTERNALS__ = {
          metadata: { currentWindow: { label: "settings" }, currentWebview: { windowLabel: "settings", label: "settings" } },
          transformCallback: (callback) => {
            window[`_${++callbacks}`] = callback;
            return callbacks;
          },
          invoke: async (cmd, args) => {
            // Rust's jump to a page, once the window listens to it.
            if (cmd === "plugin:event|listen" && args.event === "berth://settings-page")
              window.jumpTo = (payload) => window[`_${args.handler}`]({ event: args.event, id: 0, payload });
            if (cmd === "get_snapshot") return snap;
            if (cmd === "weather_search") return args.query.startsWith("Pa") ? results : [];
            // What Rust fills in of a line.
            if (cmd === "external_bar_read")
              return (
                args.line && {
                  title: null,
                  menu: [],
                  ...args.line,
                  parts: args.line.parts.map((part) => ({ tone: "normal", ...("text" in part && { strong: false, shrink: false }), ...part })),
                }
              );
            if (cmd === "external_pick") return picked;
            if (cmd === "external_page_data") return gameData;
            if (cmd === "external_live") return live;
            // Rust's answer to a wrong password.
            if (cmd === "mercedes_sign_in") throw "E-mail ou mot de passe refusé.";
            return null;
          },
        };
        window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
      },
      { snap: snapshotFor(shot), results, picked: shot.picked, gameData: GAME_DATA, live: shot.live ?? { accounts: {}, options: {}, info: {} } },
    );
    // The Mercedes reading's age counts from the fixed clock of mercedes.cjs: Sunday 6 December, 14:32.
    if (shot.mercedes)
      await context.addInitScript(() => {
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
      });
    const page = await context.newPage();
    // An installed widget's files, as external/serve.rs serves them.
    await page.route(/^http:\/\/berth-widget\./, (route) => {
      const { hostname, pathname } = new URL(route.request().url());
      if (hostname.includes("mon-jeu") && pathname === "/view.js")
        return route.fulfill({ body: GAME_VIEW, contentType: "text/javascript", headers: { "access-control-allow-origin": "*" } });
      if (shot.view && pathname === "/view.js")
        return route.fulfill({ body: shot.view, contentType: "text/javascript", headers: { "access-control-allow-origin": "*" } });
      const file = frameFile(pathname);
      return fs.existsSync(file) ? route.fulfill({ path: file, headers: { "access-control-allow-origin": "*" } }) : route.abort();
    });
    page.on("pageerror", (e) => console.log("pageerror:", e.message));
    await page.goto(`${base}/index.html?view=settings&page=${shot.page}`);
    if (shot.jump) {
      await page.waitForFunction(() => window.jumpTo);
      await page.evaluate((external) => window.jumpTo({ page: "widgets", highlight: true, target: { external } }), shot.jump);
    }
    // The window around the card is transparent; show it over the desktop colour.
    await page.addStyleTag({ content: "html{background:#191612 !important}" });
    await page.waitForSelector(".berth-set-pane h1");
    if (shot.open) await page.click(`.berth-lw:has-text("${shot.open}")`);
    if (shot.another) await page.click('[role="radio"]:has-text("Un autre lieu")');
    if (shot.find) {
      await page.fill('[aria-label="Autre lieu"]', shot.find);
      await page.waitForSelector(".berth-city-results button");
    }
    if (await page.locator(".berth-xw-host").count()) await page.waitForTimeout(500);
    if (shot.search) {
      await page.fill('[data-section="settings"] .berth-field', shot.search);
      await page.waitForSelector(".berth-city-results button");
    }
    if (shot.signIn) {
      await page.fill('input[type="email"]', "prenom@exemple.be");
      await page.click(".berth-form-go");
      await page.waitForSelector(".berth-error");
    }
    if (shot.query) {
      await page.fill('input[type="search"]', shot.query);
      // Let the zone frame transition settle before the shot.
      await page.waitForTimeout(400);
    }
    await page.evaluate(() => document.fonts.ready);
    // As the mockup scrolls to its group: its top 20 px under the pane's.
    if (shot.see)
      await page.evaluate((text) => {
        const main = document.querySelector(".berth-set-main");
        const card = [...main.querySelectorAll(".berth-wsection")].find((el) => el.textContent.startsWith(text));
        main.scrollTo(0, card.getBoundingClientRect().top - main.getBoundingClientRect().top + main.scrollTop - 20);
      }, shot.see);
    if (shot.press) {
      await page.click(`button:is([aria-label="${shot.press}"], :text-is("${shot.press}"))`);
      // A size of the preview only has to be drawn; the other buttons open a dialog or say something.
      if (shot.press.includes("×") || shot.press === "Barre") await page.waitForTimeout(500);
      else await page.waitForSelector(shot.see ? ".berth-xw-said:not(:empty)" : ".berth-dlg");
    }
    if (shot.wait) await page.waitForSelector(shot.wait, { timeout: 10_000 });
    if (shot.credits) {
      await page.click(".berth-fold summary");
      await page.evaluate(() => document.querySelector(".berth-set-main").scrollTo(0, 10000));
      await page.mouse.move(0, 0);
    } else if (shot.page === "about" && height >= 800) {
      const overflow = await page.evaluate(() => {
        const body = document.querySelector(".berth-set-main");
        return body.scrollHeight - body.clientHeight;
      });
      if (overflow > 0) throw new Error(`${shot.name}: the page overflows by ${overflow} px`);
    }
    const pane = await page.evaluate(() => {
      const main = document.querySelector(".berth-set-main");
      return main.scrollWidth - main.clientWidth;
    });
    if (pane > 0) throw new Error(`${shot.name}: the page scrolls sideways by ${pane} px`);
    const sideways = await page.evaluate(() => {
      const left = document.querySelector(".berth-set-left");
      const edge = left.getBoundingClientRect().left + left.clientWidth;
      const wide = [...left.querySelectorAll("*")]
        .filter((el) => el.getBoundingClientRect().right > edge + 0.5)
        .map((el) => `${el.tagName.toLowerCase()}.${el.className && el.className.baseVal === undefined ? el.className : ""}`);
      return { by: left.scrollWidth - left.clientWidth, wide };
    });
    if (sideways.by > 0)
      throw new Error(`${shot.name}: the part list scrolls sideways by ${sideways.by} px (${sideways.wide.slice(0, 5).join(", ")})`);
    if (shot.bottom) await page.locator(".berth-set-main").evaluate((pane) => pane.scrollTo(0, pane.scrollHeight));
    const file = path.join(outDir, `settings-${shot.name}-${theme}.png`);
    await page.screenshot({ path: file });
    console.log(file);
    await context.close();
  }
  await browser.close();
  server.close();
})();
