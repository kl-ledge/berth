// `pnpm new-widget <id> [--source]`: creates the skeleton of a widget and registers it.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { scaffold } from "./scaffold.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const args = process.argv.slice(2);
const source = args.includes("--source");
const ids = args.filter((a) => !a.startsWith("--"));
if (ids.length !== 1 || args.some((a) => a.startsWith("--") && a !== "--source")) {
  console.error("usage: pnpm new-widget <id> [--source]");
  process.exit(2);
}

const read = (path) => (existsSync(join(root, path)) ? readFileSync(join(root, path), "utf8") : undefined);
const current = { "packages/widgets/src/registry.ts": read("packages/widgets/src/registry.ts") };
if (source) current["apps/berth/src-tauri/src/sources/mod.rs"] = read("apps/berth/src-tauri/src/sources/mod.rs");

try {
  const out = scaffold(ids[0], { source }, current);
  for (const [path, content] of Object.entries(out)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), content);
    console.log(`wrote ${path}`);
  }
  console.log("Next: fill the manifest (French name and description) and the component. See docs/widgets.md.");
} catch (e) {
  console.error(`new-widget: ${e.message}`);
  process.exit(1);
}
