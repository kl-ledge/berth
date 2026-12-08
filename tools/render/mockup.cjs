// Renders a static mockup page (no `sc-if` / `sc-for` template) to a full-page PNG at device scale 2.
// Usage: node tools/render/mockup.cjs <outDir> <docs/mockups file> [theme=dark|light]
// The mockup asks Google Fonts for Geist; the app's own Geist files stand in, offline, so
// `pnpm --filter @berth/app build` must have run once.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require("playwright");

const root = path.resolve(__dirname, "../..");
const [outDir, mockupArg, theme = "dark"] = process.argv.slice(2);
if (!outDir || !mockupArg) throw new Error("usage: mockup.cjs <outDir> <mockup> [theme]");
fs.mkdirSync(outDir, { recursive: true });
const mockup = path.resolve(mockupArg);
const fonts = path.join(root, "apps/berth/dist/assets");

const fontFaces = (base) =>
  [400, 500, 600]
    .map((w) => {
      const file = fs.readdirSync(fonts).find((f) => f.startsWith(`geist-latin-${w}-normal`) && f.endsWith(".woff2"));
      return `@font-face{font-family:'Geist';font-weight:${w};src:url(${base}/fonts/${file}) format('woff2')}`;
    })
    .join("");

const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  if (name === "/mockup.html") return res.writeHead(200, { "content-type": "text/html" }).end(fs.readFileSync(mockup));
  if (name.startsWith("/fonts/")) {
    const file = path.join(fonts, path.basename(name));
    if (fs.existsSync(file)) return res.writeHead(200, { "content-type": "font/woff2" }).end(fs.readFileSync(file));
  }
  res.writeHead(404).end();
});

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  const context = await browser.newContext({ viewport: { width: 1178, height: 800 }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
  const page = await context.newPage();
  page.on("pageerror", (e) => console.log("pageerror:", e.message));
  await page.route(/fonts\.googleapis\.com/, (route) => route.fulfill({ contentType: "text/css", body: fontFaces(base) }));
  await page.goto(`${base}/mockup.html`);
  await page.evaluate(() => document.fonts.ready);
  const file = path.join(outDir, `${path.basename(mockup, ".dc.html")}.png`);
  await page.screenshot({ path: file, fullPage: true });
  console.log(file);
  await browser.close();
  server.close();
})();
