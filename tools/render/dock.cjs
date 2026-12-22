// Renders the built dock view with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/dock.cjs <outDir> [theme=dark|light]
// The dock at rest at 75, 100 and 150 %, then hovered in the middle at 100 and 150 %, then
// hovered on an icon (its name shows) and on the user separator; the keyboard focus; last,
// the first and the last icon hovered, whose long names must shift inward, at 75 and 150 %;
// then mid-drag, button held: a pinned app taken left past its neighbour, and a running app
// taken in among the pinned ones; then the docks of three screens that each show their own
// open apps, the primary's showing them all.
// The viewport is the dock window as Rust sizes it: the shell plus round(1.1 × icon) on each
// side; at rest 10 + icon + 26 high, hovered round(0.62 × icon) + 44 more.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark", surface = "opaque"] = process.argv.slice(2);
if (!outDir) throw new Error("usage: dock.cjs <outDir> [theme] [opaque|translucent]");
const glass = surface !== "opaque";
/** With a surface named, only the surface sheet's shots, over the sample wallpaper. */
const sheet = process.argv.length > 4;
fs.mkdirSync(outDir, { recursive: true });

// Stand-in app icons: a coloured rounded square with a letter, as SVG data URLs.
const iconOf = (color, letter) =>
  "data:image/svg+xml;base64," +
  Buffer.from(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="14" fill="${color}"/>` +
      `<text x="32" y="43" font-family="sans-serif" font-size="30" font-weight="700" fill="#fff" text-anchor="middle">${letter}</text></svg>`,
  ).toString("base64");
const icons = {
  "i-files": iconOf("#3d7bd6", "F"),
  "i-ledge": iconOf("#d6543d", "L"),
  "i-discord": iconOf("#5865f2", "D"),
  "i-code": iconOf("#2a7ab8", "C"),
  "i-chrome": iconOf("#2f9e5b", "G"),
  "i-terminal": iconOf("#3b3631", ">"),
};
const app = (key, name, iconId, pinned, running, active, separatorAfter = false) => ({
  kind: "app",
  key,
  name,
  iconId,
  pinned,
  running,
  active,
  separatorAfter,
  files: false,
  attention: false,
  prompt: false,
});
const items = [
  app("exe:files", "Explorateur de fichiers", "i-files", true, true, false),
  app("exe:ledge", "Ledge", "i-ledge", true, false, false),
  app("exe:discord", "Discord", "i-discord", true, false, false),
  app("exe:code", "Visual Studio Code", "i-code", true, true, false, true),
  { kind: "separator", removable: true, after: "exe:code" },
  app("exe:steelseries", "SteelSeries GG", null, true, false, false),
  { kind: "separator", removable: false, after: null },
  app("exe:chrome", "Google Chrome", "i-chrome", false, true, false),
  app("aumid:terminal", "Terminal (administrateur)", "i-terminal", false, true, true),
];

/* Three screens, one app open on each: the editor on the primary, the terminal on the second,
   the browser, pinned, on the third. */
const editor = app("exe:code", "Visual Studio Code", "i-code", false, true, true);
const terminal = app("aumid:terminal", "Terminal", "i-terminal", false, true, false);
const chrome = (running) => app("exe:chrome", "Google Chrome", "i-chrome", true, running, false);
const auto = { kind: "separator", removable: false, after: null };
const PER_SCREEN = {
  items: [chrome(true), auto, editor, terminal],
  screens: [
    { monitor: "screen-2", items: [chrome(false), auto, terminal] },
    { monitor: "screen-3", items: [chrome(true)] },
  ],
};
/** The slots the dock of `monitor` shows. */
const slotsOf = ({ items, screens }, monitor) => screens.find((s) => s.monitor === monitor)?.items ?? items;

/** The shell's logical width, as `berth-core::dock::geometry::shell_width` counts it. */
const shellWidth = (items, pct, gap) => {
  const icon = (32 * pct) / 100;
  const content = items.reduce((sum, item) => sum + (item.kind === "app" ? icon : 9), 0);
  return 32 + content + gap * (items.length - 1);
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
  { name: "dock-75", pct: 75 },
  { name: "dock-100", pct: 100 },
  { name: "dock-150", pct: 150 },
  { name: "dock-hover-100", pct: 100, hover: "middle" },
  { name: "dock-hover-150", pct: 150, hover: "middle" },
  { name: "dock-hover-icon", pct: 100, hover: "icon" },
  { name: "dock-hover-separator", pct: 100, hover: "separator" },
  { name: "dock-focus", pct: 100, focus: true },
  { name: "dock-edge-first-75", pct: 75, hover: "first" },
  { name: "dock-edge-first-150", pct: 150, hover: "first" },
  { name: "dock-edge-last-75", pct: 75, hover: "last" },
  { name: "dock-edge-last-150", pct: 150, hover: "last" },
  { name: "dock-drag-pinned", pct: 100, drag: { from: "Discord", to: "Ledge", by: -0.3 } },
  { name: "dock-drag-running", pct: 100, drag: { from: "Google Chrome", to: "SteelSeries GG", by: -0.3 } },
  { name: "dock-screen-1", pct: 100, dock: PER_SCREEN, monitor: "screen-1" },
  { name: "dock-screen-2", pct: 100, dock: PER_SCREEN, monitor: "screen-2" },
  { name: "dock-screen-3", pct: 100, dock: PER_SCREEN, monitor: "screen-3" },
];

/* The surface sheet: the shell at rest and with a name shown, over a sample wallpaper. The plate is a
   native window with Windows' acrylic, which no browser draws: a CSS blur of the page's
   wallpaper stands in for it, so these renders judge the shell's dress, not the acrylic. */
const GLASS_SHOTS = ["dock-100", "dock-hover-icon"];
const WALLPAPER = "linear-gradient(120deg, #2b4c7e 0%, #c0392b 35%, #f4d03f 55%, #1e8449 75%, #f5f5f5 100%)";

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  for (const shot of sheet ? SHOTS.filter((s) => GLASS_SHOTS.includes(s.name)) : SHOTS) {
    const icon = (32 * shot.pct) / 100;
    const gap = 12;
    const dock = shot.dock ?? { items, screens: [] };
    const width = Math.round(shellWidth(slotsOf(dock, shot.monitor), shot.pct, gap) + 2 * Math.round(1.1 * icon));
    const rest = Math.round(10 + icon + 26);
    const height = shot.hover || shot.drag ? rest + Math.round(0.62 * icon) + 44 : rest;
    const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
    const settings = { ...fixture.settings, surface, glassPct: glass ? 100 : 0 };
    const snapshot = { ...fixture, settings, dock: { ...dock, pct: shot.pct, gap, magnify: true } };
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
    await page.goto(`${base}/index.html?view=dock${shot.monitor ? `&monitor=${shot.monitor}` : ""}`);
    // The window is transparent over the desktop; a wallpaper-like ground stands in for it.
    const ground = sheet ? WALLPAPER : theme === "dark" ? "#191612" : "#e1dcd6";
    await page.addStyleTag({ content: `html{height:100%;background:${ground} !important}` });
    if (glass) await page.addStyleTag({ content: `.berth-dock-shell{backdrop-filter:blur(30px) saturate(1.25)}` });
    await page.waitForSelector(".berth-dock-shell .dk img");
    await page.evaluate(() => document.fonts.ready);
    if (shot.hover) {
      const targets = {
        middle: page.locator(".berth-dock-shell"),
        icon: page.getByRole("button", { name: "Visual Studio Code" }),
        separator: page.getByRole("button", { name: "Séparateur : cliquer pour le retirer" }),
        first: page.getByRole("button", { name: "Explorateur de fichiers" }),
        last: page.getByRole("button", { name: "Terminal (administrateur)" }),
      };
      const target = await targets[shot.hover].boundingBox();
      await page.mouse.move(target.x + target.width / 2, target.y + target.height - 20, { steps: 4 });
      await page.waitForTimeout(400);
    }
    if (shot.drag) {
      // Pressed on the app, then dropped a little before the target's centre, button held.
      const from = await page.getByRole("button", { name: shot.drag.from }).boundingBox();
      const to = await page.getByRole("button", { name: shot.drag.to }).boundingBox();
      const y = from.y + from.height / 2;
      await page.mouse.move(from.x + from.width / 2, y, { steps: 2 });
      await page.waitForTimeout(300);
      await page.mouse.down();
      await page.mouse.move(to.x + to.width * (0.5 + shot.drag.by), y, { steps: 12 });
      await page.waitForTimeout(400);
    }
    if (shot.focus) {
      await page.keyboard.press("Tab");
      await page.keyboard.press("ArrowRight");
    }
    const file = path.join(outDir, sheet ? `${shot.name}-${surface}-${theme}.png` : `${shot.name}-${theme}.png`);
    await page.screenshot({ path: file });
    console.log(file);
    await context.close();
  }
  await browser.close();
  server.close();
})();
