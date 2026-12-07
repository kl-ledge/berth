// Renders the mockup's control center, to compare with the view's renders at device scale 2.
// Usage: node tools/render/mockup-cc.cjs <outDir> [theme=dark|light]
// The mockup is a template (`sc-if`, `sc-for`, `{{…}}`) driven by its own `Component` script,
// whose runtime (support.js) is not in the repository: a stand-in runs the script with the
// control center open, expands the template in the page, then the panel is cropped.
// Two images: the panel, and the panel with the output list unfolded.
const path = require("path");
const fs = require("fs");
const http = require("http");
const { chromium } = require(
  "/home/paradow/Workspace/harness-assistant/node_modules/.pnpm/playwright@1.64.1/node_modules/playwright",
);

const root = path.resolve(__dirname, "../..");
const [outDir, theme = "dark"] = process.argv.slice(2);
if (!outDir) throw new Error("usage: mockup-cc.cjs <outDir> [theme]");
fs.mkdirSync(outDir, { recursive: true });
const mockup = path.join(root, "docs/mockups", theme === "dark" ? "berth-proto.dc.html" : "berth-proto-clair.dc.html");
const fonts = path.join(root, "apps/berth/dist/assets");

// The stand-in runtime: runs the Component with the given state, then expands the template.
const support = `
class DCLogic { constructor(props) { this.props = props; } setState() {} }
window.addEventListener("DOMContentLoaded", () => {
  const source = document.querySelector("script[data-dc-script]").textContent;
  const Component = new Function("DCLogic", source + "; return Component;")(DCLogic);
  const component = new Component({});
  Object.assign(component.state, JSON.parse(new URLSearchParams(location.search).get("state")));
  const vals = component.renderVals();
  const run = (expr, scope) => new Function("scope", "with (scope) { return (" + expr + "); }")(scope);
  const fill = (text, scope) => text.replace(/{{([^}]*)}}/g, (_, expr) => {
    const value = run(expr, scope);
    return typeof value === "function" ? "" : String(value);
  });
  const expand = (node, scope) => {
    for (const child of Array.from(node.childNodes)) {
      if (child.nodeType === 3) { child.data = fill(child.data, scope); continue; }
      if (child.nodeType !== 1) continue;
      const tag = child.tagName.toLowerCase();
      if (tag === "sc-if" || tag === "sc-for") {
        const out = document.createDocumentFragment();
        const items = tag === "sc-if"
          ? (run(child.getAttribute("value").slice(2, -2), scope) ? [scope] : [])
          : run(child.getAttribute("list").slice(2, -2), scope).map((item) => ({ ...scope, [child.getAttribute("as")]: item }));
        for (const inner of items) {
          const copy = child.cloneNode(true);
          expand(copy, inner);
          out.append(...copy.childNodes);
        }
        child.replaceWith(out);
        continue;
      }
      for (const attr of Array.from(child.attributes)) {
        if (/^on/i.test(attr.name)) child.removeAttribute(attr.name);
        else if (attr.name === "defaultvalue") { child.removeAttribute(attr.name); child.value = fill(attr.value, scope); }
        else attr.value = fill(attr.value, scope);
      }
      expand(tag === "template" ? child.content : child, scope);
    }
  };
  expand(document.querySelector("x-dc"), vals);
  document.body.dataset.ready = "true";
});
`;
// The mockup asks Google Fonts for Geist; the app's own Geist files stand in, offline.
const fontFaces = (base) =>
  [400, 500, 600]
    .map((w) => {
      const file = fs.readdirSync(fonts).find((f) => f.startsWith(`geist-latin-${w}-normal`) && f.endsWith(".woff2"));
      return `@font-face{font-family:'Geist';font-weight:${w};src:url(${base}/fonts/${file}) format('woff2')}`;
    })
    .join("");

const server = http.createServer((req, res) => {
  const name = new URL(req.url, "http://x").pathname;
  if (name === "/support.js") return res.writeHead(200, { "content-type": "text/javascript" }).end(support);
  if (name === "/mockup.html") return res.writeHead(200, { "content-type": "text/html" }).end(fs.readFileSync(mockup));
  if (name.startsWith("/fonts/")) {
    const file = path.join(fonts, path.basename(name));
    if (fs.existsSync(file)) return res.writeHead(200, { "content-type": "font/woff2" }).end(fs.readFileSync(file));
  }
  res.writeHead(404).end();
});

const SHOTS = [
  { name: "mockup-cc", state: { open: "cc" } },
  { name: "mockup-cc-outputs", state: { open: "cc", devOpen: true } },
];

(async () => {
  await new Promise((resolve) => server.listen(0, resolve));
  const base = `http://127.0.0.1:${server.address().port}`;
  const browser = await chromium.launch();
  for (const shot of SHOTS) {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2, colorScheme: theme, locale: "fr-FR" });
    const page = await context.newPage();
    page.on("pageerror", (e) => console.log("pageerror:", e.message));
    await page.route(/fonts\.googleapis\.com/, (route) => route.fulfill({ contentType: "text/css", body: fontFaces(base) }));
    await page.goto(`${base}/mockup.html?state=${encodeURIComponent(JSON.stringify(shot.state))}`);
    await page.waitForSelector("body[data-ready]");
    await page.evaluate(() => document.fonts.ready);
    // The same crop as the view's renders (tools/render/bar.cjs): the right 380 px under the bar.
    const file = path.join(outDir, `${shot.name}-${theme}.png`);
    await page.screenshot({ path: file, clip: { x: 1440 - 380, y: 0, width: 380, height: 640 } });
    console.log(file);
    await context.close();
  }
  await browser.close();
  server.close();
})();
