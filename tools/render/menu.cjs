// Renders the built menu view with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/menu.cjs <outDir> [theme=dark|light]
// The dock menus: an app with windows (one of them in front, one with a long title), a
// pinned app without windows, the dock's background; on the dock of a second screen that shows
// its own open apps, a pinned app open on another screen only (no « Fermer ») and an app open
// on this one; then the tile menu. Each image is the
// menu window as Rust fits it: the card the view reports in `show_menu`, plus 8 px on each
// side and 28 px below for the shadow.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark"] = process.argv.slice(2);
if (!outDir) throw new Error("usage: menu.cjs <outDir> [theme]");
fs.mkdirSync(outDir, { recursive: true });

const app = (key, name, pinned, running, active, separatorAfter = false) => ({
  kind: "app",
  key,
  name,
  iconId: null,
  pinned,
  running,
  active,
  separatorAfter,
  files: false,
  attention: false,
  prompt: false,
});
const items = [
  app("exe:files", "Explorateur de fichiers", true, true, true, true),
  { kind: "separator", removable: true, after: "exe:files" },
  app("exe:notepad", "Bloc-notes", true, false, false),
  { kind: "separator", removable: false, after: null },
  app("aumid:terminal", "Terminal", false, true, false),
];
const windows = {
  "exe:files": [
    { id: 1, title: "Documents", current: true },
    { id: 2, title: "Téléchargements", current: false },
    { id: 3, title: "Une fenêtre au titre beaucoup trop long pour tenir dans le menu", current: false },
  ],
  "exe:chrome": [{ id: 5, title: "Agenda – Chrome", current: false }],
  "aumid:terminal": [{ id: 4, title: "PowerShell", current: false }],
};
/* The browser, pinned, is open on another screen than `screen-2`, the terminal on it. */
const auto = { kind: "separator", removable: false, after: null };
const terminal = app("aumid:terminal", "Terminal", false, true, false);
const PER_SCREEN = {
  items: [app("exe:chrome", "Google Chrome", true, true, false), auto, terminal],
  screens: [{ monitor: "screen-2", items: [app("exe:chrome", "Google Chrome", true, false, false), auto, terminal] }],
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
  { name: "dock-menu-app-windows", query: `kind=dockApp&key=${encodeURIComponent("exe:files")}` },
  { name: "dock-menu-app-unpinned", query: `kind=dockApp&key=${encodeURIComponent("aumid:terminal")}` },
  { name: "dock-menu-pinned-closed", query: `kind=dockApp&key=${encodeURIComponent("exe:notepad")}` },
  { name: "dock-menu-background", query: "kind=dockBackground" },
  { name: "dock-menu-open-elsewhere", dock: PER_SCREEN, query: `kind=dockApp&key=${encodeURIComponent("exe:chrome")}&monitor=screen-2` },
  { name: "dock-menu-open-here", dock: PER_SCREEN, query: `kind=dockApp&key=${encodeURIComponent("aumid:terminal")}&monitor=screen-2` },
  { name: "tile-menu", query: "kind=tile&id=3" },
];

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  for (const shot of SHOTS) {
    const context = await browser.newContext({ viewport: { width: 400, height: 500 }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
    // Without motion the card shows at once, without waiting for `berth://popup-shown`.
    const settings = { ...fixture.settings, motion: "none" };
    const snapshot = { ...fixture, settings, dock: { ...fixture.dock, ...(shot.dock ?? { items }) } };
    await context.addInitScript(
      ({ snap, windows }) => {
        let callbacks = 0;
        window.__shown = null;
        window.__TAURI_INTERNALS__ = {
          transformCallback: () => ++callbacks,
          metadata: { currentWindow: { label: "menu" }, currentWebview: { windowLabel: "menu", label: "menu" } },
          invoke: async (cmd, args) => {
            if (cmd === "get_snapshot") return snap;
            if (cmd === "dock_windows") return windows[args.key] ?? [];
            if (cmd === "show_menu") window.__shown = args.card;
            return null;
          },
        };
        window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
      },
      { snap: snapshot, windows },
    );
    const page = await context.newPage();
    page.on("pageerror", (e) => console.log("pageerror:", e.message));
    await page.goto(`${base}/index.html?view=menu&${shot.query}`);
    await page.evaluate(() => document.fonts.ready);
    await page.waitForFunction(() => window.__shown !== null);
    const card = await page.evaluate(() => window.__shown);
    await page.setViewportSize({ width: card.width + 16, height: card.height + 28 });
    // The window is transparent over the desktop; a wallpaper-like ground stands in for it.
    await page.addStyleTag({ content: `html{background:${theme === "dark" ? "#191612" : "#e1dcd6"} !important}` });
    await page.waitForTimeout(100);
    const file = path.join(outDir, `${shot.name}-${theme}.png`);
    await page.screenshot({ path: file });
    console.log(file, `${card.width}x${card.height}`);
    await context.close();
  }
  await browser.close();
  server.close();
})();
