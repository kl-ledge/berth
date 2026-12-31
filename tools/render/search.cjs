// Renders the built search panel with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/search.cjs <outDir> [theme=dark|light] [surface=opaque|translucent]
// One image per text: empty field (six applications), « chr » (best result, applications,
// web), « wifi » (settings), « 12*7 » (calculation), « rapport » (files), and the tallest
// card: 14 rows under six headers with the failure line, past Rust's 800 px bound, so the
// list scrolls inside the card (one image at the top, one scrolled to the last row), and the
// same card in a window clamped to a short work area (1080p at 150 %), its list scrolled.
// With a surface: « chr » and « rapport » only, named <shot>-<surface>-<theme>.png, over a
// colourful ground, with Rust reporting the acrylic on for a glass surface (the window is
// then the card alone). A browser has no Windows acrylic: the ground shows through the tint
// unblurred, so these images check the dress and the margin, not the contrast.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark", surface] = process.argv.slice(2);
if (!outDir) throw new Error("usage: search.cjs <outDir> [theme] [surface]");
if (surface && !["opaque", "translucent"].includes(surface)) throw new Error(`unknown surface ${surface}`);
const glass = surface !== undefined && surface !== "opaque";
/** Where the card sits in its window: 24 px around an opaque card, none under glass. */
const margin = glass ? 0 : 24;
const GROUND = {
  dark: "linear-gradient(100deg, #f4efe6 0 18%, #d6543d 30%, #3a1f4f 52%, #0d1b2a 70%, #6fa8dc 88%)",
  light: "linear-gradient(100deg, #101010 0 18%, #d6543d 30%, #8e7cc3 52%, #fff8e7 70%, #2a6f97 88%)",
};
fs.mkdirSync(outDir, { recursive: true });

// Stand-in application icons: a coloured rounded square with a letter.
const icon = (color, letter) =>
  "data:image/svg+xml;base64," +
  Buffer.from(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16" rx="4" fill="${color}"/>` +
      `<text x="8" y="12" font-family="sans-serif" font-size="10" font-weight="700" fill="#fff" text-anchor="middle">${letter}</text></svg>`,
  ).toString("base64");
const icons = {
  chrome: icon("#1a73e8", "C"),
  remote: icon("#34a853", "R"),
  charmap: icon("#5f6368", "A"),
  vscode: icon("#0078d4", "V"),
  terminal: icon("#3b3631", ">"),
  files: icon("#f2b33d", "F"),
  discord: icon("#5865f2", "D"),
  spotify: icon("#1db954", "S"),
};

const app = (name, iconId) => ({ key: `app:${name}`, kind: "app", title: name, subtitle: null, iconId });
const setting = (title) => ({ key: `setting:${title}`, kind: "setting", title, subtitle: "Réglages", iconId: null });
const file = (name, folder) => ({ key: `file:${folder}\\${name}`, kind: "file", title: name, subtitle: folder, iconId: null });
const web = (text) => ({ key: `web:${text}`, kind: "web", title: `Rechercher « ${text} » sur le web`, subtitle: null, iconId: null });

// What the core answers per text; `files` only comes with `search_files`.
const ANSWERS = {
  // The worst case the core can send: 14 rows (its cap), every group, the best result.
  max: {
    top: app("Google Chrome", "chrome"),
    groups: [
      {
        kind: "app",
        hits: [
          app("Visual Studio Code", "vscode"),
          app("Terminal", "terminal"),
          app("Explorateur de fichiers", "files"),
          app("Discord", "discord"),
          app("Spotify", "spotify"),
        ],
      },
      { kind: "setting", hits: [setting("Mode avion"), setting("Mise à jour"), setting("Son"), setting("Écran")] },
      { kind: "calc", hits: [{ key: "calc:max", kind: "calc", title: "= 42", subtitle: "max", iconId: null }] },
      { kind: "web", hits: [web("max")] },
    ],
    files: { kind: "file", hits: [file("max.txt", "C:\\Users\\lea\\Documents"), file("maximes.md", "C:\\Users\\lea\\Desktop")] },
  },
  "": {
    top: null,
    groups: [
      {
        kind: "app",
        hits: [
          app("Google Chrome", "chrome"),
          app("Visual Studio Code", "vscode"),
          app("Terminal", "terminal"),
          app("Explorateur de fichiers", "files"),
          app("Discord", "discord"),
          app("Spotify", "spotify"),
        ],
      },
    ],
  },
  chr: {
    top: app("Google Chrome", "chrome"),
    groups: [
      { kind: "app", hits: [app("Chrome Remote Desktop", "remote"), app("Table des caractères", "charmap")] },
      { kind: "web", hits: [web("chr")] },
    ],
  },
  wifi: {
    top: setting("Wi-Fi"),
    groups: [
      { kind: "setting", hits: [setting("Réseau et Internet"), setting("Point d'accès sans fil mobile"), setting("Mode avion")] },
      { kind: "web", hits: [web("wifi")] },
    ],
  },
  "12*7": {
    top: { key: "calc:12*7", kind: "calc", title: "= 84", subtitle: "12*7", iconId: null },
    groups: [{ kind: "web", hits: [web("12*7")] }],
  },
  rapport: {
    top: null,
    groups: [{ kind: "web", hits: [web("rapport")] }],
    files: {
      kind: "file",
      hits: [
        file("rapport-annuel-2026.pdf", "C:\\Users\\lea\\Documents\\Comptabilité"),
        file("Rapport de stage.docx", "C:\\Users\\lea\\Documents"),
        file("rapport-réunion-novembre.md", "C:\\Users\\lea\\Desktop"),
        file("rapports-mensuels.xlsx", "C:\\Users\\lea\\OneDrive\\Bureau partagé\\Archives 2025\\Finances"),
      ],
    },
  },
};

const MIME = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".woff": "font/woff" };
const dist = path.join(root, "apps/berth/dist");
const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  const file = path.join(dist, name === "/" ? "index.html" : name);
  if (!file.startsWith(dist) || !fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": MIME[path.extname(file)] || "application/octet-stream" }).end(fs.readFileSync(file));
});

const SHOTS = [
  { name: "search-empty", text: "" },
  { name: "search-chr", text: "chr" },
  { name: "search-wifi", text: "wifi" },
  { name: "search-calc", text: "12*7" },
  { name: "search-files", text: "rapport" },
  { name: "search-max", text: "max", fail: true },
  { name: "search-max-end", text: "max", fail: true, end: true },
  { name: "search-max-short", text: "max", fail: true, end: true, height: 690 },
];

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  const shots = surface ? SHOTS.filter((shot) => ["search-chr", "search-files"].includes(shot.name)) : SHOTS;
  const snapshot = {
    ...fixture,
    settings: {
      ...fixture.settings,
      ...(surface ? { surface, worn: { ...fixture.settings.worn, windows: surface === "translucent" ? 100 : 0 } } : {}),
    },
  };
  for (const shot of shots) {
    const context = await browser.newContext({
      viewport: { width: 640 + 2 * margin, height: shot.height ?? 900 },
      deviceScaleFactor: 2,
      colorScheme: theme,
      locale: "fr-FR",
    });
    await context.addInitScript(
      ({ snap, answers, icons, glass }) => {
        let callbacks = 0;
        const answer = (args, withFiles) => {
          const found = answers[args.text] ?? { top: null, groups: [] };
          // Files come after applications and settings, before calculation and web.
          const at = found.groups.findIndex((group) => group.kind === "calc" || group.kind === "web");
          const groups = [...found.groups];
          if (withFiles && found.files) groups.splice(at < 0 ? groups.length : at, 0, found.files);
          return { queryId: args.queryId, top: found.top, groups };
        };
        window.__TAURI_INTERNALS__ = {
          metadata: { currentWindow: { label: "search" }, currentWebview: { windowLabel: "search", label: "search" } },
          transformCallback: () => ++callbacks,
          invoke: async (cmd, args) => {
            if (cmd === "get_snapshot") return snap;
            if (cmd === "search_query") return answer(args, false);
            if (cmd === "search_files") return answer(args, true);
            if (cmd === "search_icon") return icons[args.id] ?? null;
            if (cmd === "search_glass") return glass;
            if (cmd === "search_open") throw "failed";
            return null;
          },
        };
        window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
      },
      { snap: snapshot, answers: ANSWERS, icons, glass },
    );
    const page = await context.newPage();
    page.on("pageerror", (e) => console.log("pageerror:", e.message));
    await page.goto(`${base}/index.html?view=search`);
    // The window is transparent over the desktop; a wallpaper-like ground stands in for it.
    const ground = surface ? GROUND[theme] : theme === "dark" ? "#191612" : "#e1dcd6";
    await page.addStyleTag({ content: `html{background:${ground} !important; min-height:100%}` });
    await page.waitForSelector('.berth-search [role="option"]');
    await page.evaluate(() => document.fonts.ready);
    if (shot.text) await page.getByRole("combobox").fill(shot.text);
    // Past the 150 ms pause after which the files are asked for.
    await page.waitForTimeout(400);
    if (shot.fail) {
      await page.keyboard.press("Enter");
      await page.waitForSelector('[role="alert"]');
    }
    if (shot.end) for (let i = 0; i < 13; i += 1) await page.keyboard.press("ArrowDown");
    const list = await page.locator(".berth-search-list").evaluate((el) => `list ${el.clientHeight}/${el.scrollHeight}`);
    const card = await page.locator(".berth-search").boundingBox();
    const file = path.join(outDir, `${shot.name}${surface ? `-${surface}` : ""}-${theme}.png`);
    await page.screenshot({ path: file, clip: { x: 0, y: 0, width: 640 + 2 * margin, height: Math.ceil(card.y + card.height + margin) } });
    console.log(file, `card ${card.width}×${card.height}`, list);
    await context.close();
  }
  await browser.close();
  server.close();
})();
