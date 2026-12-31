// Renders the « Quoi de neuf » video of a release from its scene page to apps/berth/public/whats-new/<x.y.z>.webm.
// Usage: node tools/render/whats-new.cjs <x.y.z> [frame=<seconds>]
// The scene is docs/mockups/whats-new/<x.y.z>/scene.html. It exposes `render(t)` and `DURATION`; this script
// steps it frame by frame at 30 fps in Chromium (Playwright), so every frame is exact whatever the machine's
// load, then encodes the frames with ffmpeg to WebM VP8, 1280×720, no audio, and checks the 3 MB budget.
// With `frame=<seconds>`, it writes only that frame as a PNG in the system's temp folder, to look at a moment.
// Fonts come from the built app (Geist), offline: `pnpm --filter @berth/app build` must have run once.
// ffmpeg must be on the PATH; it is not a repository dependency.
const path = require("path");
const fs = require("fs");
const os = require("os");
const http = require("http");
const { execFileSync } = require("child_process");
const { chromium } = require("playwright");

const FPS = 30;
const BUDGET = 3 * 1024 * 1024;
const root = path.resolve(__dirname, "../..");
const [version, frameArg] = process.argv.slice(2);
if (!version || !/^\d+\.\d+\.\d+$/.test(version)) throw new Error("usage: whats-new.cjs <x.y.z> [frame=<seconds>]");
const scene = path.join(root, "docs/mockups/whats-new", version, "scene.html");
if (!fs.existsSync(scene)) throw new Error(`no scene: ${scene}`);
const fonts = path.join(root, "apps/berth/dist/assets");
if (!fs.existsSync(fonts)) throw new Error("build the app first: pnpm --filter @berth/app build");

const fontCss = [400, 500, 600]
  .map((w) => {
    const file = fs.readdirSync(fonts).find((f) => f.startsWith(`geist-latin-${w}-normal`) && f.endsWith(".woff2"));
    return `@font-face{font-family:'Geist';font-weight:${w};src:url(/fonts/${file}) format('woff2')}`;
  })
  .join("");

const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  if (name === "/scene.html") return res.writeHead(200, { "content-type": "text/html" }).end(fs.readFileSync(scene));
  if (name === "/fonts.css") return res.writeHead(200, { "content-type": "text/css" }).end(fontCss);
  if (name.startsWith("/fonts/")) {
    const file = path.join(fonts, path.basename(name));
    if (fs.existsSync(file)) return res.writeHead(200, { "content-type": "font/woff2" }).end(fs.readFileSync(file));
  }
  res.writeHead(404).end();
});

(async () => {
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1, colorScheme: "dark", locale: "fr-FR" });
  await page.goto(`http://127.0.0.1:${server.address().port}/scene.html?t=0`);
  await page.evaluate(() => document.fonts.ready);
  const frames = fs.mkdtempSync(path.join(os.tmpdir(), `berth-whats-new-${version}-`));
  try {
    if (frameArg) {
      const t = Number(frameArg.replace(/^frame=/, ""));
      await page.evaluate((s) => window.render(s), t);
      const out = path.join(frames, `frame-${t}.png`);
      await page.screenshot({ path: out });
      console.log(out);
      return;
    }
    const duration = await page.evaluate(() => window.DURATION);
    const count = Math.round(duration * FPS);
    for (let i = 0; i < count; i++) {
      await page.evaluate((s) => window.render(s), i / FPS);
      await page.screenshot({ path: path.join(frames, `${String(i).padStart(5, "0")}.png`) });
    }
    const outDir = path.join(root, "apps/berth/public/whats-new");
    fs.mkdirSync(outDir, { recursive: true });
    const out = path.join(outDir, `${version}.webm`);
    // VP8, never VP9: WebView2 fails to decode VP9 on some graphics cards (seen on an RX 7900 XTX). Two passes,
    // with a rate that keeps 45 s under the budget: the UI is flat colour, so it stays sharp.
    const common = ["-y", "-framerate", String(FPS), "-i", path.join(frames, "%05d.png"), "-an", "-c:v", "libvpx", "-pix_fmt", "yuv420p"];
    const quality = ["-b:v", "480k", "-crf", "8", "-quality", "good", "-cpu-used", "0", "-threads", "8", "-r", String(FPS)];
    execFileSync("ffmpeg", [...common, ...quality, "-pass", "1", "-passlogfile", path.join(frames, "pass"), "-f", "webm", os.devNull], {
      stdio: "ignore",
    });
    execFileSync("ffmpeg", [...common, ...quality, "-pass", "2", "-passlogfile", path.join(frames, "pass"), out], { stdio: "ignore" });
    const size = fs.statSync(out).size;
    console.log(`${path.relative(root, out)}: ${count} frames, ${(count / FPS).toFixed(1)} s, ${(size / 1024 / 1024).toFixed(2)} MB`);
    if (size > BUDGET) throw new Error(`over the 3 MB budget: ${size} bytes`);
  } finally {
    if (!frameArg) fs.rmSync(frames, { recursive: true, force: true });
    await browser.close();
    server.close();
  }
})().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
