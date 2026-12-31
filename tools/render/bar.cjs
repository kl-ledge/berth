// Renders the built top bar and its panels with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/bar.cjs <outDir> [theme=dark|light] [transparency=0..100]
// The bar window is the strip alone: one image of it at 75, 100 and 150 %, one on the desktop and one on the Start menu.
// Its menus, the notification area's list and the control center are drawn by the panel window
// (`index.html?view=panel&opening=…`), one opening each, cropped to the card plus 8 px on each side
// and 28 px below for the shadow: the Berth menu (by the pointer and by the keyboard), the
// application's menu, « Fenêtre », « Aide », the hidden icons (five, sixteen, and sixteen under the
// pointer), then the control center: by the pointer and by the keyboard, its output list unfolded,
// a long list that scrolls, a screen without DDC/CI, a brightness being read, no output at all, a
// low battery, a charging one and none; then the Mercedes widget in the bar (charging, done, unplugged,
// signed out, preheating; mercedes.cjs) and its menu with the preheat entry in its four looks; then the Ledge widget in the bar (waiting, calm) and its menu (ledge.cjs); then the missions widget in the bar
// (waiting, crowd, calm, waits, none, offline, outdated, stopped, unreachable) and its menu (waiting, calm, offline; missions.cjs). Panels do not zoom with the bar, so they are drawn at 100 %
// only; a drag between the list and the bar spans two windows and is not drawn. With a transparency,
// worn by the bar and by its panels alike:
// the closed bar and the open panels (the control center among them) at 100 %, named
// <shot>-<transparency>-<theme>.png, over a colourful ground. A browser has no Windows acrylic: the
// ground stands in for the blurred wallpaper the acrylic would show.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");
const { MERCEDES } = require("./mercedes.cjs");
const { LEDGE } = require("./ledge.cjs");
const { MISSIONS } = require("./missions.cjs");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir, theme = "dark", pct] = process.argv.slice(2);
if (!outDir) throw new Error("usage: bar.cjs <outDir> [theme] [transparency]");
if (pct !== undefined && !(Number(pct) >= 0 && Number(pct) <= 100)) throw new Error(`transparency is 0 to 100, not ${pct}`);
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
  app: { name: "Terminal", iconId: "icon-1", startMenu: false },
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
  panel: null,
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

const LOW = { percent: 12, charging: false, filling: false, minutesLeft: 25 };
const CHARGING = { percent: 64, charging: true, filling: true, minutesLeft: null };

// The lines of an installed widget in the bar: the mockup's, every tone, one too long, and none.
const CLOCK = "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2";
const text = (value, tone = "normal", more = {}) => ({ text: value, tone, strong: false, shrink: false, ...more });
const shown = (...parts) => ({ kind: "shown", line: { parts, title: null, menu: [] } });
const TONES = ["normal", "soft", "accent", "success", "warning", "error"];
const LONG = "Un titre beaucoup trop long pour tenir dans la barre à côté des autres widgets";
const LINES = {
  mockup: shown({ icon: CLOCK, tone: "soft" }, text("44 j", "normal", { strong: true }), text("Vacances", "soft", { shrink: true })),
  texts: shown(...TONES.map((tone) => text(tone, tone))),
  badges: shown(...TONES.slice(0, 5).flatMap((tone) => ({ badge: "+2", tone })), { icon: CLOCK, tone: "warning" }, { icon: CLOCK, tone: "error" }),
  long: shown({ icon: CLOCK, tone: "accent" }, text("44 jours", "normal", { strong: true }), text(LONG, "soft", { shrink: true }), {
    badge: "+12",
    tone: "accent",
  }),
  longer: shown({ icon: CLOCK, tone: "accent" }, text(LONG), text(LONG, "soft", { shrink: true }), { badge: "+12", tone: "accent" }),
  stopped: { kind: "stopped" },
  // The disks' example, with the entries its line adds to the menu.
  disks: {
    kind: "shown",
    line: {
      parts: [
        { icon: "M4 6a8 3 0 1 0 16 0a8 3 0 1 0-16 0M4 6v12a8 3 0 0 0 16 0V6", tone: "soft" },
        text("C: 40 Go", "error"),
        text("D: 1\u202f200 Go"),
      ],
      title: null,
      menu: [
        { label: "Mesurer maintenant", action: "measure", payload: null, icon: "M20 11a8 8 0 1 0-2.3 5.7M20 5v6h-6", disabled: false },
        { label: "Vider la corbeille", action: "empty", payload: null, icon: null, disabled: true },
      ],
    },
  },
  mixed: shown(
    { text: "Un titre", tone: "normal", strong: false, shrink: false },
    ...Array(4).fill({ icon: CLOCK, tone: "soft" }),
    ...Array(3).fill({ badge: "+12", tone: "accent" }),
  ),
  // No icon nor badge to stay when room is short: the first text has to.
  "words-2": shown(text("Paris"), text("Bruxelles")),
  "words-3": shown(text("Paris"), text("Bruxelles"), text("Namur")),
  "words-shrink": shown(text("Vacances", "soft", { shrink: true }), text("Paris")),
  signs: shown(...Array(4).fill({ icon: CLOCK, tone: "soft" }), ...Array(4).fill({ badge: "+12", tone: "accent" })),
};
const READINGS = {
  network: { link: "wifi", name: "Réseau", down: 12_400_000, up: 1_800_000, downHistory: [], upHistory: [] },
  system: { cpu: 42, cpuHistory: [], gpu: 71, gpuHistory: [], memUsed: 21e9, memTotal: 34e9, disks: [] },
};
const installed = (state) => ({ ...fixture.external[0], icon: CLOCK, bar: { hint: "Les jours qui restent", state, flashes: 0, attempt: 0 } });

/** The bar window's shots; `pct` is the bar's zoom. */
const BAR_SHOTS = [
  { name: "bar-75", pct: 75 },
  { name: "bar-100", pct: 100 },
  { name: "bar-150", pct: 150 },
  { name: "bar-desktop", pct: 100, desktop: true },
  { name: "bar-start", pct: 100, start: true },
  ...["charging", "done", "unplugged", "unset", "preheat-on"].map((state) => ({ name: `bar-mercedes-${state}`, pct: 100, mercedes: state })),
  ...["waiting", "calm"].map((state) => ({ name: `bar-ledge-${state}`, pct: 100, ledge: state })),
  ...["waiting", "crowd", "calm", "waits", "none", "offline", "outdated", "stopped", "unreachable"].map((state) => ({
    name: `bar-missions-${state}`,
    pct: 100,
    missions: state,
  })),
  ...Object.keys(LINES).map((line) => ({ name: `bar-line-${line}`, pct: 100, line })),
  // As a screen of 1920 px at 150 %: three long lines beside two of Berth's widgets.
  ...["longer", "signs", "mixed"].flatMap((line) => [
    { name: `bar-crowd-${line}`, pct: 100, line, crowd: true, width: 1280 },
    { name: `bar-tight-${line}`, pct: 100, line, crowd: true, width: 1100 },
    { name: `bar-editor-crowd-${line}`, pct: 100, line, crowd: true, width: 1280, editing: true },
  ]),
  { name: "bar-line-flash", pct: 100, line: "mockup", flash: true },
  { name: "bar-line-editor", pct: 100, line: "mockup", editing: true },
];
/** The panel window's shots: one opening of `target` each; `cc` changes the control center's readouts. */
const PANEL_SHOTS = [
  { name: "menu-berth", target: { kind: "berthMenu" } },
  { name: "menu-berth-keyboard", target: { kind: "berthMenu" }, keyboard: true },
  { name: "menu-app", target: { kind: "appMenu", index: 0 } },
  { name: "menu-window", target: { kind: "windowMenu" } },
  { name: "menu-help", target: { kind: "help" } },
  { name: "tray-list", target: { kind: "tray" } },
  { name: "tray-list-long", target: { kind: "tray" }, long: true },
  { name: "tray-list-long-hover", target: { kind: "tray" }, long: true, hoverList: true },
  { name: "cc", target: { kind: "control" }, cc: {} },
  { name: "cc-keyboard", target: { kind: "control" }, keyboard: true, cc: {} },
  { name: "cc-outputs", target: { kind: "control" }, cc: { unfold: true } },
  { name: "cc-outputs-long", target: { kind: "control" }, cc: { unfold: true, outputs: longOutputs } },
  { name: "cc-unsupported", target: { kind: "control" }, cc: { brightness: { kind: "unsupported" } } },
  { name: "cc-reading", target: { kind: "control" }, cc: { brightness: { kind: "reading" } } },
  { name: "cc-no-output", target: { kind: "control" }, cc: { outputs: [], volume: null } },
  { name: "cc-battery-low", target: { kind: "control" }, cc: { battery: LOW } },
  { name: "cc-battery-charging", target: { kind: "control" }, cc: { battery: CHARGING } },
  { name: "cc-no-battery", target: { kind: "control" }, cc: { battery: null } },
  ...["charging", "preheat-sending", "preheat-on", "preheat-failed"].map((state) => ({
    name: `menu-mercedes-${state}`,
    target: { kind: "barWidget", widget: "mercedes" },
    mercedes: state,
  })),
  { name: "menu-ledge-waiting", target: { kind: "barWidget", widget: "ledge" }, ledge: "waiting" },
  ...["waiting", "calm", "offline"].map((state) => ({
    name: `menu-missions-${state}`,
    target: { kind: "barWidget", widget: "ledge-missions" },
    missions: state,
  })),
  { name: "menu-line", target: { kind: "barWidget", widget: "countdown" }, line: "mockup" },
  { name: "menu-line-disks", target: { kind: "barWidget", widget: "countdown" }, line: "disks" },
  {
    name: "menu-line-gave-up",
    target: { kind: "barWidget", widget: "countdown" },
    line: "disks",
    widget: { program: { state: "stopped", message: "Arrêté." } },
  },
  { name: "menu-line-not-allowed", target: { kind: "barWidget", widget: "countdown" }, line: "disks", widget: { allowed: false } },
  { name: "menu-line-stopped", target: { kind: "barWidget", widget: "countdown" }, line: "stopped" },
  { name: "editor-line", target: { kind: "barEdit" }, line: "mockup", offered: true },
];

/** Whether the panels are seen through, so that Rust puts the glass behind their window; never behind the bar. */
const glass = Number(pct ?? 0) > 0;
/** What the bar and its panels wear at `pct`; the fixture's own without one. */
const transparency =
  pct === undefined
    ? {}
    : { surface: glass ? "translucent" : "opaque", worn: { ...fixture.settings.worn, topbar: Number(pct), windows: Number(pct) } };
const FADE_SHOTS = ["bar-100", "menu-berth", "menu-app", "menu-window", "tray-list", "cc", ...Object.keys(LINES).map((line) => `bar-line-${line}`)];
/** Only these images, by the start of their names: `ONLY=bar-line,menu-line`. */
const only = process.env.ONLY?.split(",");
const pick = (list) => list.filter(({ name }) => (!pct || FADE_SHOTS.includes(name)) && (!only || only.some((start) => name.startsWith(start))));
// A soft stand-in for a blurred wallpaper: bright and dark zones side by side, so that the
// tints show over both.
const GROUND = {
  dark: "linear-gradient(100deg, #f4efe6 0 18%, #d6543d 30%, #3a1f4f 52%, #0d1b2a 70%, #6fa8dc 88%)",
  light: "linear-gradient(100deg, #101010 0 18%, #d6543d 30%, #8e7cc3 52%, #fff8e7 70%, #2a6f97 88%)",
};
const ground = pct ? GROUND[theme] : theme === "dark" ? "#191612" : "#e1dcd6";

/** The snapshot of one shot. */
function snapshotOf(shot) {
  const cc = shot.cc ?? {};
  const status = {
    ...bar.status,
    ...(cc.outputs && { outputs: cc.outputs }),
    ...(cc.volume !== undefined && { volume: cc.volume }),
    ...(cc.battery !== undefined && { battery: cc.battery }),
  };
  return {
    ...fixture,
    bar: {
      ...bar,
      ...(shot.desktop && { app: null }),
      ...(shot.start && { app: { name: "Démarrer", iconId: null, startMenu: true } }),
      ...(shot.long && { tray: longTray }),
      status,
      brightness: [{ monitor: "primary", brightness: cc.brightness ?? LEVEL }],
      ...(shot.editing && { panel: { monitor: "primary", target: { kind: "barEdit" } } }),
    },
    ...(shot.crowd && { widgets: { ...fixture.widgets, ...READINGS } }),
    ...(shot.line && {
      external: (shot.crowd ? ["a", "b", "c"] : ["countdown"]).map((id) => ({ ...installed(LINES[shot.line]), ...shot.widget, id })),
    }),
    // No motion: a panel shows at once, without its opening animation.
    settings: {
      ...fixture.settings,
      barPct: shot.pct ?? 100,
      motion: "none",
      ...transparency,
      ...(shot.mercedes && { barWidgets: ["mercedes"] }),
      ...(shot.ledge && { barWidgets: ["ledge"] }),
      ...(shot.line && { barWidgets: shot.offered ? ["system"] : shot.crowd ? ["a", "network", "b", "system", "c"] : ["countdown", "system"] }),
      ...(shot.missions && { barWidgets: ["ledge", "ledge-missions"] }),
    },
    ...(shot.mercedes && { widgets: { ...fixture.widgets, mercedes: MERCEDES[shot.mercedes] } }),
    ...(shot.ledge && { widgets: { ...fixture.widgets, ledge: LEDGE[shot.ledge] } }),
    ...(shot.missions && { widgets: { ...fixture.widgets, ledge: LEDGE.calm, "ledge-missions": MISSIONS[shot.missions] } }),
  };
}

/** A page with the mocked bridge for `snap`, at `url`, over the ground. */
async function pageOf(browser, base, { snap, label, url, width, height, popupGlass }) {
  const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
  await context.addInitScript(
    ({ snap, label, icon, windows, trayImages, popupGlass }) => {
      let callbacks = 0;
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label }, currentWebview: { windowLabel: label, label } },
        transformCallback: () => ++callbacks,
        invoke: async (cmd, args) => {
          if (cmd === "get_snapshot") return snap;
          if (cmd === "app_icon") return icon;
          if (cmd === "tray_image") return trayImages[args.id] ?? null;
          if (cmd === "app_windows") return windows;
          if (cmd === "recycle_bin_is_empty") return false;
          if (cmd === "popup_glass") return popupGlass;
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
    { snap, label, icon, windows, trayImages, popupGlass },
  );
  const page = await context.newPage();
  page.on("pageerror", (e) => console.log("pageerror:", e.message));
  await page.goto(url);
  // The window is transparent over the desktop; a wallpaper-like ground stands in for it.
  await page.addStyleTag({ content: `html{background:${ground} !important; min-height:100%}` });
  return { context, page };
}

const fileOf = (shot) => path.join(outDir, `${shot.name}${pct ? `-${pct}` : ""}-${theme}.png`);

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  // Headless Chromium hides scrollbars by default; WebView2 shows them.
  const browser = await chromium.launch({ ignoreDefaultArgs: ["--hide-scrollbars"] });
  for (const shot of pick(BAR_SHOTS)) {
    const { context, page } = await pageOf(browser, base, {
      snap: snapshotOf(shot),
      label: "bar-1",
      url: `${base}/index.html?view=bar&monitor=primary`,
      width: shot.width ?? 1100,
      height: Math.round((32 * shot.pct) / 100) + 8,
      popupGlass: false,
    });
    await page.waitForSelector(".berth-bar .bb");
    await page.evaluate(() => document.fonts.ready);
    // No motion, no flash: its look alone is drawn.
    if (shot.flash) {
      await page.evaluate(() => (document.querySelector(".berth-bar-widget").dataset.flash = ""));
      await page.waitForTimeout(350);
    }
    if (shot.crowd) {
      // Each widget's width, and how much of what it shows is cut: a part in two, or a line of Berth's.
      const rooms = await page.$$eval(".berth-bar-widget, .berth-chip", (all) => {
        const zone = document.querySelector(".berth-bar-widgets").getBoundingClientRect();
        return all.map((el) => {
          const line = el.querySelector(".berth-line");
          const box = el.getBoundingClientRect();
          const frame = line?.getBoundingClientRect();
          const parts = line ? [...line.children].map((part) => part.getBoundingClientRect()) : [];
          const inRow = parts.filter((part) => part.top < frame.bottom - 0.5);
          return {
            width: Math.round(box.width),
            out: Math.max(0, Math.round(box.right - zone.right)),
            cut: line
              ? inRow.filter((part) => part.right > frame.right + 0.5).length
              : Math.max(
                  0,
                  Math.round(
                    (el.classList.contains("berth-chip") ? el.firstElementChild : el).scrollWidth -
                      (el.classList.contains("berth-chip") ? el.firstElementChild : el).clientWidth,
                  ),
                ),
            ...(line && { parts: `${inRow.length}/${parts.length}` }),
          };
        });
      });
      console.log(shot.name, rooms.map((room) => JSON.stringify(room)).join(" "));
    } else if (shot.line?.startsWith("long")) {
      const cut = await page.$$eval(".berth-line > *", (parts) => parts.map((part) => part.scrollWidth - part.clientWidth));
      const wide = await page.$eval(".berth-line", (line) => line.getBoundingClientRect().width);
      console.log(`${shot.name}: ${wide} px wide, cut by ${cut.join(", ")} px`);
    }
    if (shot.line) {
      // From 20 to 360 px, in which widths the line shows nothing at all.
      const empty = await page.$eval(".berth-line", (line) => {
        const widths = [];
        for (let width = 20; width <= 360; width += 1) {
          line.style.cssText = `flex: none; width: ${width}px`;
          const { bottom } = line.getBoundingClientRect();
          const drawn = [...line.children].some((part) => {
            const box = (part.querySelector(":scope > span") ?? part).getBoundingClientRect();
            return box.width > 0 && box.top < bottom - 0.5;
          });
          if (!drawn) widths.push(width);
        }
        line.style.cssText = "";
        return widths;
      });
      if (empty.length > 0) {
        console.log(`${shot.name}: EMPTY from ${empty[0]} to ${empty.at(-1)} px`);
        process.exitCode = 1;
      }
    }
    await page.screenshot({ path: fileOf(shot) });
    console.log(fileOf(shot));
    await context.close();
  }
  let count = 0;
  for (const shot of pick(PANEL_SHOTS)) {
    const opening = { target: shot.target, monitor: "primary", anchorX: 8, count: ++count, focusFirst: Boolean(shot.keyboard) };
    const { context, page } = await pageOf(browser, base, {
      snap: snapshotOf(shot),
      label: "panel",
      url: `${base}/index.html?view=panel&opening=${encodeURIComponent(JSON.stringify(opening))}`,
      width: 700,
      height: 900,
      popupGlass: glass,
    });
    await page.waitForSelector(".berth-panel");
    await page.evaluate(() => document.fonts.ready);
    // The pointer rests off the card so no hover tints it.
    if (!shot.keyboard) await page.mouse.move(1, 899);
    if (shot.cc?.unfold) await page.getByRole("button", { name: /^Sortie audio/ }).click();
    if (shot.hoverList) {
      // The pointer over the list, off the scrollbar: the minimized thumb appears.
      await page.getByRole("menuitem", { name: "Steam" }).hover();
    }
    // The window menu answers after `app_windows`; the rest settles in a frame or two.
    await page.waitForTimeout(200);
    const card = await page.locator(".berth-panel").boundingBox();
    const x = Math.max(0, card.x - 8);
    const y = Math.max(0, card.y - 8);
    await page.screenshot({ path: fileOf(shot), clip: { x, y, width: card.width + 16, height: Math.min(900 - y, card.height + 36) } });
    console.log(fileOf(shot));
    await context.close();
  }
  await browser.close();
  server.close();
})();
