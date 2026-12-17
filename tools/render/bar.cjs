// Renders the built top bar view with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/bar.cjs <outDir> [theme=dark|light] [surface=opaque|translucent]
// Without a surface: one image of the closed bar at 75, 100 and 150 %, then one per open menu at
// 100 %, then the notification area: list open, a row dragged towards the bar, a pinned icon dragged
// towards the list, over a plain ground; then the control center (cropped to the right 380 px, like
// tools/render/mockup-cc.cjs): open by the pointer and by the keyboard, its output list unfolded, a
// long list that scrolls, a screen without DDC/CI, a brightness being read, no output at all, and
// open at 150 %. With a surface: the closed bar and the open panels (the control center among them)
// at 100 %, named <shot>-<surface>-<theme>.png, over a colourful ground. A browser has no Windows
// acrylic: the ground stands in for the blurred wallpaper the acrylic would show.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark", surface] = process.argv.slice(2);
if (!outDir) throw new Error("usage: bar.cjs <outDir> [theme] [surface]");
if (surface && !["opaque", "translucent"].includes(surface)) throw new Error(`unknown surface ${surface}`);
fs.mkdirSync(outDir, { recursive: true });

// A stand-in application icon: a dark rounded square with a prompt, as an SVG data URL.
const icon =
  "data:image/svg+xml;base64," +
  Buffer.from(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16" rx="3.5" fill="#3b3631"/>' +
      '<path d="M4 5l3 3-3 3M8.5 11h4" stroke="#f3eee6" stroke-width="1.4" fill="none" stroke-linecap="round"/></svg>',
  ).toString("base64");
// Stand-in tray images: a coloured rounded square with a letter, one per application.
const trayImage = (color, letter) =>
  "data:image/svg+xml;base64," +
  Buffer.from(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16" rx="4" fill="${color}"/>` +
      `<text x="8" y="12" font-family="sans-serif" font-size="10" font-weight="700" fill="#fff" text-anchor="middle">${letter}</text></svg>`,
  ).toString("base64");
const trayImages = {
  "img-discord": trayImage("#5865f2", "D"),
  "img-ledge": trayImage("#d6543d", "L"),
  "img-steelseries": trayImage("#f39c12", "S"),
  "img-steam": trayImage("#1b2838", "S"),
  "img-epic": trayImage("#2a2a2a", "E"),
  "img-amd": trayImage("#c0392b", "A"),
};
const tray = {
  pinned: [
    { key: "guid:{ledge}", tip: "Ledge Desktop", name: "Ledge Desktop", imageId: "img-ledge" },
    { key: "guid:{discord}", tip: "Discord", name: "Discord", imageId: "img-discord" },
  ],
  hidden: [
    { key: "guid:{steelseries}", tip: "SteelSeries GG", name: "SteelSeries GG", imageId: "img-steelseries" },
    { key: "guid:{steam}", tip: "Steam", name: "Steam", imageId: "img-steam" },
    { key: "guid:{epic}", tip: "Epic Games", name: "Epic Games", imageId: "img-epic" },
    { key: "guid:{amd}", tip: "AMD Software", name: "AMD Software", imageId: "img-amd" },
    { key: "exe:c:\\program files\\powercolor\\keystone.exe#1", tip: "", name: "Keystone", imageId: null },
  ],
};
// A long overflow (16 icons), for the fixed-size list and its scrollbar.
const longTray = {
  pinned: tray.pinned,
  hidden: [
    ...tray.hidden,
    ...Array.from({ length: 11 }, (_, i) => ({ key: `guid:{more-${i}}`, tip: `Application ${i + 1}`, name: `Application ${i + 1}`, imageId: null })),
  ],
};
// The control center's readouts, from the mockup's state: wired, Bluetooth on, dark mode on in the
// dark theme only, volume 65, brightness 80, three outputs with Haut-parleurs current.
const outputs = [
  { id: "out-1", name: "Haut-parleurs", current: true },
  { id: "out-2", name: "Casque", current: false },
  { id: "out-3", name: "Écran (HDMI)", current: false },
];
// Ten outputs with long names, as on the owner's machine (SteelSeries Sonar alone makes several).
const longOutputs = [
  { id: "long-0", name: "Haut-parleurs (Realtek(R) Audio)", current: false },
  ...["Gaming", "Chat", "Media", "Aux", "Microphone", "Stream"].map((role, i) => ({
    id: `long-${i + 1}`,
    name: `SteelSeries Sonar - ${role} (SteelSeries Sonar Virtual Audio Device)`,
    current: i === 0,
  })),
  { id: "long-7", name: "Casque (Arctis Nova Pro Wireless)", current: false },
  { id: "long-8", name: "LG ULTRAGEAR (NVIDIA High Definition Audio)", current: false },
  { id: "long-9", name: "Écran portrait (AMD High Definition Audio Device)", current: false },
];
const LEVEL = { kind: "level", percent: 80 };
const bar = {
  app: { name: "Terminal", iconId: "icon-1" },
  tray,
  status: {
    volume: { percent: 65, muted: false },
    network: { kind: "wired" },
    battery: { percent: 80, charging: false, filling: false, minutesLeft: 190 },
    outputs,
    bluetooth: "on",
    darkMode: theme === "dark",
    dnd: false,
  },
  // The page opens as the bar of the monitor "primary" (`&monitor=primary`).
  brightness: [{ monitor: "primary", brightness: LEVEL }],
};
const windows = [
  { id: 1, title: "Terminal", current: true },
  { id: 2, title: "PowerShell", current: false },
  { id: 3, title: "Une fenêtre au titre beaucoup trop long pour tenir dans le menu", current: false },
];

const MIME = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".woff": "font/woff" };
const dist = path.join(root, "apps/berth/dist");
const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  const file = path.join(dist, name === "/" ? "index.html" : name);
  if (!file.startsWith(dist) || !fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": MIME[path.extname(file)] || "application/octet-stream" }).end(fs.readFileSync(file));
});

const SHOTS = [
  { name: "bar-75", pct: 75 },
  { name: "bar-100", pct: 100 },
  { name: "bar-150", pct: 150 },
  { name: "bar-desktop", pct: 100, desktop: true },
  { name: "menu-berth", pct: 100, open: "Menu Berth" },
  { name: "menu-berth-keyboard", pct: 100, open: "Menu Berth", keyboard: true },
  { name: "menu-berth-150", pct: 150, open: "Menu Berth" },
  { name: "menu-app", pct: 100, open: "Terminal" },
  { name: "menu-window", pct: 100, open: "Fenêtre" },
  { name: "menu-help", pct: 100, open: "Aide" },
  { name: "tray-list", pct: 100, open: "Icônes masquées (5)" },
  { name: "tray-list-150", pct: 150, open: "Icônes masquées (5)" },
  { name: "tray-drag-to-bar", pct: 100, open: "Icônes masquées (5)", drag: "row" },
  { name: "tray-drag-to-list", pct: 100, open: "Icônes masquées (5)", drag: "pinned" },
  { name: "tray-list-long", pct: 100, open: "Icônes masquées (16)", long: true },
  { name: "tray-list-long-150", pct: 150, open: "Icônes masquées (16)", long: true },
  { name: "tray-list-long-hover", pct: 100, open: "Icônes masquées (16)", long: true, hoverList: true },
  { name: "cc", pct: 100, cc: {} },
  { name: "cc-keyboard", pct: 100, cc: { keyboard: true } },
  { name: "cc-outputs", pct: 100, cc: { unfold: true } },
  { name: "cc-outputs-long", pct: 100, cc: { unfold: true, outputs: longOutputs } },
  { name: "cc-unsupported", pct: 100, cc: { brightness: { kind: "unsupported" } } },
  { name: "cc-reading", pct: 100, cc: { brightness: { kind: "reading" } } },
  { name: "cc-no-output", pct: 100, cc: { outputs: [], volume: null } },
  { name: "cc-150", pct: 150, cc: {} },
];

/** The snapshot's surface and slider for `surface`: translucent at Transparence 100, else the fixture's. */
const surfaceSettings = (surface) => (surface === "translucent" ? { surface, glassPct: 100 } : surface ? { surface, glassPct: 0 } : {});
const SURFACE_SHOTS = ["bar-100", "menu-berth", "menu-app", "menu-window", "tray-list", "cc"];
const shots = surface ? SHOTS.filter((shot) => SURFACE_SHOTS.includes(shot.name)) : SHOTS;
// A soft stand-in for a blurred wallpaper: bright and dark zones side by side, so that the
// tints show over both.
const GROUND = {
  dark: "linear-gradient(100deg, #f4efe6 0 18%, #d6543d 30%, #3a1f4f 52%, #0d1b2a 70%, #6fa8dc 88%)",
  light: "linear-gradient(100deg, #101010 0 18%, #d6543d 30%, #8e7cc3 52%, #fff8e7 70%, #2a6f97 88%)",
};

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  // Headless Chromium hides scrollbars by default; WebView2 shows them.
  const browser = await chromium.launch({ ignoreDefaultArgs: ["--hide-scrollbars"] });
  for (const shot of shots) {
    const height = shot.cc ? 640 : shot.open ? 440 : Math.round((32 * shot.pct) / 100) + 8;
    const context = await browser.newContext({ viewport: { width: 1100, height }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
    const cc = shot.cc && {
      status: {
        ...bar.status,
        ...(shot.cc.outputs && { outputs: shot.cc.outputs }),
        ...(shot.cc.volume !== undefined && { volume: shot.cc.volume }),
      },
      brightness: [{ monitor: "primary", brightness: shot.cc.brightness ?? LEVEL }],
    };
    const snapshot = {
      ...fixture,
      bar: shot.desktop ? { ...bar, app: null } : shot.long ? { ...bar, tray: longTray } : cc ? { ...bar, ...cc } : bar,
      settings: { ...fixture.settings, barPct: shot.pct, ...surfaceSettings(surface) },
    };
    await context.addInitScript(
      ({ snap, icon, windows, trayImages, glass }) => {
        let callbacks = 0;
        window.__TAURI_INTERNALS__ = {
          metadata: { currentWindow: { label: "bar-1" }, currentWebview: { windowLabel: "bar-1", label: "bar-1" } },
          transformCallback: () => ++callbacks,
          invoke: async (cmd, args) => {
            if (cmd === "get_snapshot") return snap;
            if (cmd === "app_icon") return icon;
            if (cmd === "tray_image") return trayImages[args.id] ?? null;
            if (cmd === "app_windows") return windows;
            if (cmd === "recycle_bin_is_empty") return false;
            // Rust takes the acrylic off while a panel is open.
            if (cmd === "bar_glass") return glass;
            return null;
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
      { snap: snapshot, icon, windows, trayImages, glass: surface !== undefined && surface !== "opaque" && !shot.open && !shot.cc },
    );
    const page = await context.newPage();
    page.on("pageerror", (e) => console.log("pageerror:", e.message));
    await page.goto(`${base}/index.html?view=bar&monitor=primary`);
    // The window is transparent over the desktop; a wallpaper-like ground stands in for it.
    const ground = surface ? GROUND[theme] : theme === "dark" ? "#191612" : "#e1dcd6";
    await page.addStyleTag({ content: `html{background:${ground} !important; min-height:100%}` });
    await page.waitForSelector(".berth-bar .bb");
    await page.evaluate(() => document.fonts.ready);
    if (shot.open) {
      const button = page.getByRole("button", { name: shot.open, exact: true });
      if (shot.keyboard) {
        await button.focus();
        await page.keyboard.press("ArrowDown");
        await page.keyboard.press("ArrowDown");
      } else {
        await button.click();
        await button.hover();
      }
      await page.waitForSelector('[role="menu"] [role^="menuitem"]');
      await page.waitForTimeout(100);
    }
    if (shot.cc) {
      const button = page.getByRole("button", { name: /^Centre de contrôle/ });
      if (shot.cc.keyboard) {
        await button.focus();
        await page.keyboard.press("ArrowDown");
      } else {
        await button.click();
      }
      await page.waitForSelector('[role="dialog"]');
      if (shot.cc.unfold) await page.getByRole("button", { name: /^Sortie audio/ }).click();
      // The pointer rests off the panel so no hover tints it.
      if (!shot.cc.keyboard) await page.mouse.move(10, 600);
      await page.waitForTimeout(200);
    }
    if (shot.hoverList) {
      // The pointer over the list, off the scrollbar: the minimized thumb appears.
      await page.getByRole("menuitem", { name: "Steam" }).hover();
      await page.waitForTimeout(100);
    }
    if (shot.drag) {
      // A press, then a move past the 4 px threshold onto the target zone; no release.
      const from = shot.drag === "row" ? page.getByRole("menuitem", { name: "Steam" }) : page.getByRole("button", { name: "Discord" });
      const to = shot.drag === "row" ? page.locator('[data-tray-zone="bar"]') : page.getByRole("menuitem", { name: "Epic Games" });
      const a = await from.boundingBox();
      const b = await to.boundingBox();
      await page.mouse.move(a.x + a.width / 2, a.y + a.height / 2);
      await page.mouse.down();
      await page.mouse.move(a.x + a.width / 2 + 6, a.y + a.height / 2, { steps: 2 });
      await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 4 });
      await page.waitForTimeout(100);
    }
    const file = path.join(outDir, `${shot.name}${surface ? `-${surface}` : ""}-${theme}.png`);
    await page.screenshot({ path: file, ...(shot.cc && { clip: { x: 1100 - 380, y: 0, width: 380, height } }) });
    console.log(file);
    await context.close();
  }
  await browser.close();
  server.close();
})();
