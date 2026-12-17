// Renders the bar's status bubble (volume, network, battery) with a mocked Tauri bridge and saves PNGs at device scale 2.
// Usage: node tools/render/status-tip.cjs <outDir>
// One image per case, dark and light, named <case>-<theme>.png, cropped to the card plus a little shadow room:
// volume, muted, Wi-Fi with rates, Wi-Fi pending, wired, offline, battery, low battery. The bubble's window is
// drawn from `index.html?view=status-tip`; the mocked `status_tip_content` answers the case's item. Motion is
// set to none in the snapshot, so the card shows at once without waiting for `berth://popup-shown`.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const fixture = JSON.parse(fs.readFileSync(path.join(root, "crates/berth-core/tests/fixtures/snapshot.json"), "utf8"));
const [outDir] = process.argv.slice(2);
if (!outDir) throw new Error("usage: status-tip.cjs <outDir>");
fs.mkdirSync(outDir, { recursive: true });

const outputs = [
  { id: "out-1", name: "Haut-parleurs", current: true },
  { id: "out-2", name: "Casque", current: false },
];
const history = [0, 0, 0, 0, 0, 0, 0, 0];
const network = (name, down, up) => ({ link: "wifi", name, down, up, downHistory: history, upHistory: history });

/** The cases: the item hovered, the readouts it changes and the network widget's data (`undefined`: absent). */
const CASES = [
  { name: "volume", item: "volume", status: { volume: { percent: 65, muted: false } } },
  { name: "muted", item: "volume", status: { volume: { percent: 65, muted: true } } },
  { name: "wifi", item: "network", status: { network: { kind: "wifi", bars: 3 } }, net: network("Maison-5G", 12400000, 310000) },
  { name: "wifi-pending", item: "network", status: { network: { kind: "wifi", bars: 3 } } },
  { name: "wired", item: "network", status: { network: { kind: "wired" } }, net: { ...network("Réseau 2", 2100000, 90000), link: "wired" } },
  { name: "offline", item: "network", status: { network: { kind: "offline" } } },
  { name: "battery", item: "battery", status: { battery: { percent: 72, charging: false, filling: false, minutesLeft: 190 } } },
  { name: "battery-low", item: "battery", status: { battery: { percent: 15, charging: false, filling: false, minutesLeft: 25 } } },
];

const MIME = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".woff": "font/woff" };
const dist = path.join(root, "apps/berth/dist");
const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  const file = path.join(dist, name === "/" ? "index.html" : name);
  if (!file.startsWith(dist) || !fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": MIME[path.extname(file)] || "application/octet-stream" }).end(fs.readFileSync(file));
});

/** The snapshot of one case. */
function snapshotOf(shot, theme) {
  return {
    ...fixture,
    bar: { ...fixture.bar, status: { ...fixture.bar.status, outputs, ...shot.status } },
    widgets: { ...fixture.widgets, network: shot.net },
    settings: { ...fixture.settings, theme, motion: "none", surface: "opaque", glassPct: 0 },
  };
}

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  for (const theme of ["dark", "light"]) {
    for (const shot of CASES) {
      const context = await browser.newContext({ viewport: { width: 400, height: 200 }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
      await context.addInitScript(
        ({ snap, item }) => {
          let callbacks = 0;
          const label = "status-tip";
          window.__TAURI_INTERNALS__ = {
            metadata: { currentWindow: { label }, currentWebview: { windowLabel: label, label } },
            transformCallback: () => ++callbacks,
            invoke: async (cmd) => {
              if (cmd === "get_snapshot") return snap;
              if (cmd === "status_tip_content") return { opening: 1, item };
              if (cmd === "popup_glass") return false;
              return null;
            },
          };
          window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
        },
        { snap: snapshotOf(shot, theme), item: shot.item },
      );
      const page = await context.newPage();
      page.on("pageerror", (e) => console.log("pageerror:", e.message));
      await page.goto(`${base}/index.html?view=status-tip`);
      await page.addStyleTag({ content: `html{background:${theme === "dark" ? "#191612" : "#e1dcd6"} !important; min-height:100%}` });
      await page.waitForSelector(".berth-status-tip");
      await page.evaluate(() => document.fonts.ready);
      await page.waitForTimeout(200);
      const card = await page.locator(".berth-status-tip").boundingBox();
      const x = Math.max(0, card.x - 8);
      const y = Math.max(0, card.y - 8);
      const file = path.join(outDir, `${shot.name}-${theme}.png`);
      await page.screenshot({ path: file, clip: { x, y, width: card.width + 16, height: card.height + 28 } });
      console.log(file);
      await context.close();
    }
  }
  await browser.close();
  server.close();
})();
